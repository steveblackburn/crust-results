use crate::lzma::state::LZMAState;
use crate::lzma::packet::{LZMAPacket, lzma_packet_cmp, LZMAPacketType};
use crate::lzma::lzma_packet_encoder::lzma_encode_packet;
use crate::lzma::perplexity_encoder::PerplexityEncoder;
use crate::packet_slab::PacketSlab;
use crate::packet_slab_undo_stack::{PacketSlabUndo, PacketSlabUndoStack};
use crate::optim::top_k_packet_finder::TopKPacketFinder;
use rand::Rng;

pub struct PacketSlabNeighbour<'a> {
    pub init_state: LZMAState<'a>,
    pub slab: &'a mut PacketSlab,
    pub perplexity: u64,
    pub undo_stack: PacketSlabUndoStack,
}

impl<'a> PacketSlabNeighbour<'a> {
    pub fn new(slab: &'a mut PacketSlab, init_state: LZMAState<'a>) -> Self {
        PacketSlabNeighbour {
            init_state,
            slab,
            perplexity: 0,
            undo_stack: PacketSlabUndoStack::new(),
        }
    }

    fn save_packet_at_position(undo_stack: &mut PacketSlabUndoStack, packet: LZMAPacket, position: usize) {
        let undo = PacketSlabUndo {
            position,
            old_packet: packet,
        };
        undo_stack.insert(undo);
    }

    fn rand_max_dist<R: Rng>(count: usize, num: usize, rng: &mut R) -> usize {
        let mut rnd = rng.gen_range(0..count);
        for _ in 1..num {
            rnd = std::cmp::max(rnd, rng.gen_range(0..count));
        }
        rnd
    }

    fn pick_random_next_packet_from_top_k<R: Rng>(
        lzma_state: &LZMAState,
        packet_finder: &mut TopKPacketFinder,
        packets: &mut [LZMAPacket],
        best: bool,
        rng: &mut R,
    ) -> bool {
        packet_finder.find(lzma_state, packets);
        let count = packet_finder.count();
        if count == 0 {
            return false;
        }

        let mut choice = Self::rand_max_dist(count, 8, rng);
        if rng.gen_ratio(1, 8) || best {
            choice = count - 1;
        }

        while let Some(packet) = packet_finder.pop() {
            if choice == 0 {
                packets[lzma_state.position] = packet;
                return true;
            }
                if choice > 0 { choice -= 1; }
        }
        false
    }

    fn validate_long_rep_packet(lzma_state: &LZMAState, packet: LZMAPacket) -> bool {
        assert_eq!(packet.packet_type, LZMAPacketType::LongRep);
        let lzma_state_data = lzma_state.data;
        let dist_idx = packet.dist as usize;
        let rep_dist = lzma_state.dists[dist_idx] as usize;
        let rep_start = if lzma_state.position > rep_dist { lzma_state.position - rep_dist - 1 } else { return false; };
        let current = lzma_state.position;
        let len = packet.len as usize;

        if current + len > lzma_state_data.len() || rep_start + len > lzma_state_data.len() {
            return false;
        }

        lzma_state_data[rep_start..rep_start + len] == lzma_state_data[current..current + len]
    }

    fn repair_remaining_packets<R: Rng>(
        undo_stack: &mut PacketSlabUndoStack,
        perplexity_acc: &mut u64,
        lzma_state: &mut LZMAState,
        packet_finder: &mut TopKPacketFinder,
        packets: &mut [LZMAPacket],
        rng: &mut R,
    ) {
        let mut count = 0;
        let lzma_state_data = lzma_state.data;

        while lzma_state.position < lzma_state.data_size {
            count += 1;
            let pos = lzma_state.position;
            let old_packet = packets[pos];
            let mut packet = old_packet;

            if packet.packet_type == LZMAPacketType::ShortRep || packet.packet_type == LZMAPacketType::Literal {
                let rep0_dist = lzma_state.dists[0] as usize;
                if lzma_state.position > rep0_dist {
                    let rep0_pos = lzma_state.position - rep0_dist - 1;
                    if lzma_state_data[lzma_state.position] == lzma_state_data[rep0_pos] {
                        if count < 4 {
                            packet = LZMAPacket::short_rep_packet();
                        }
                    } else {
                        packet = LZMAPacket::literal();
                    }
                } else {
                    packet = LZMAPacket::literal();
                }
            }

            if packet.packet_type == LZMAPacketType::LongRep {
                let mut dist_index = 0;
                while !Self::validate_long_rep_packet(lzma_state, packet) && dist_index < 4 {
                    packet.dist = dist_index;
                    dist_index += 1;
                }
                if !Self::validate_long_rep_packet(lzma_state, packet) {
                    Self::pick_random_next_packet_from_top_k(lzma_state, packet_finder, packets, rng.gen_ratio(1, 4), rng);
                    packet = packets[pos]; // updated by pick_random
                }
            }

            if !lzma_packet_cmp(&old_packet, &packet) {
                Self::save_packet_at_position(undo_stack, old_packet, pos);
                packets[pos] = packet;
            }

            let mut perplexity = 0;
            {
                let mut enc = PerplexityEncoder::new(&mut perplexity);
                lzma_encode_packet(lzma_state, &mut enc, packet);
            }
            *perplexity_acc += perplexity;
        }
    }

    fn mutate_next_packet<R: Rng>(
        undo_stack: &mut PacketSlabUndoStack,
        lzma_state: &LZMAState,
        packet_finder: &mut TopKPacketFinder,
        packets: &mut [LZMAPacket],
        rng: &mut R,
    ) -> bool {
        let pos = lzma_state.position;
        let lzma_state_data = lzma_state.data;

        if pos + 1 < lzma_state.data_size && rng.gen_ratio(1, 2) {
            let first_packet = packets[pos];
            let second_packet = packets[pos + 1];

            if (first_packet.packet_type == LZMAPacketType::LongRep || first_packet.packet_type == LZMAPacketType::Match_) 
                && first_packet.len > 2 {
                
                Self::save_packet_at_position(undo_stack, first_packet, pos);
                Self::save_packet_at_position(undo_stack, second_packet, pos + 1);
                
                packets[pos + 1] = first_packet;
                packets[pos + 1].len -= 1;
                packets[pos] = LZMAPacket::literal();
                return true;
            } else if first_packet.packet_type == LZMAPacketType::Literal || first_packet.packet_type == LZMAPacketType::ShortRep {
                if second_packet.packet_type == LZMAPacketType::Match_ || second_packet.packet_type == LZMAPacketType::LongRep {
                    let rep_start = if second_packet.packet_type == LZMAPacketType::LongRep {
                        let dist_idx = second_packet.dist as usize;
                        if pos > lzma_state.dists[dist_idx] as usize { pos - lzma_state.dists[dist_idx] as usize } else { 0 }
                    } else {
                        if pos > second_packet.dist as usize { pos - second_packet.dist as usize } else { 0 }
                    };

                    if second_packet.len < 273 && rep_start > 0 && lzma_state_data[pos] == lzma_state_data[rep_start - 1] {
                        Self::save_packet_at_position(undo_stack, first_packet, pos);
                        packets[pos] = second_packet;
                        packets[pos].len += 1;
                        return true;
                    }
                }
            }
        }

        Self::save_packet_at_position(undo_stack, packets[pos], pos);
        Self::pick_random_next_packet_from_top_k(lzma_state, packet_finder, packets, false, rng)
    }

    pub fn generate<R: Rng>(&mut self, packet_finder: &mut TopKPacketFinder, rng: &mut R) -> bool {
        let packet_count = self.slab.count();
        if packet_count == 0 {
            return false;
        }
        let mutation_target = rng.gen_range(0..packet_count);

        let packets = self.slab.packets_mut();
        let mut lzma_state = self.init_state.clone();
        
        let mut perplexity = 0;
        let mut count = 0;
        {
            let mut enc = PerplexityEncoder::new(&mut perplexity);
            while lzma_state.position < lzma_state.data_size {
                if count == mutation_target {
                    break;
                }
                count += 1;
                let pos = lzma_state.position;
                lzma_encode_packet(&mut lzma_state, &mut enc, packets[pos]);
            }
        }
        self.perplexity = perplexity;

        if !Self::mutate_next_packet(&mut self.undo_stack, &lzma_state, packet_finder, packets, rng) {
            return false;
        }

        let pos = lzma_state.position;
        {
            let mut enc = PerplexityEncoder::new(&mut self.perplexity);
            lzma_encode_packet(&mut lzma_state, &mut enc, packets[pos]);
        }

        Self::repair_remaining_packets(&mut self.undo_stack, &mut self.perplexity, &mut lzma_state, packet_finder, packets, rng);
        true
    }

    pub fn undo(&mut self) {
        self.undo_stack.apply(self.slab);
    }

    pub fn undo_count(&self) -> usize {
        self.undo_stack.count()
    }
}

use crate::lzma::state::LZMAState;
use crate::lzma::packet::{LZMAPacket, lzma_packet_cmp};
use crate::lzma::lzma_packet_encoder::lzma_encode_packet;
use crate::lzma::perplexity_encoder::PerplexityEncoder;
use crate::interfaces::encoder_interface::EncoderInterface;
use crate::optim::packet_enumerator::PacketEnumerator;
use crate::max_heap::MaxHeap;

#[derive(Clone, Copy, Debug)]
pub struct TopKEntry {
    pub packet: LZMAPacket,
    pub cost: f32,
}

impl PartialEq for TopKEntry {
    fn eq(&self, other: &Self) -> bool {
        self.cost == other.cost
    }
}

impl PartialOrd for TopKEntry {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        // We want a Max-Heap based on cost, but BinaryHeap in Rust is Max-Heap.
        // Our MaxHeap implementation expects standard PartialOrd where bubble-up is node > parent.
        // C code: sign(entry_a->cost - entry_b->cost);
        // If entry_a > entry_b, order is Greater.
        self.cost.partial_cmp(&other.cost)
    }
}

pub struct TopKPacketFinder<'a> {
    pub size: usize,
    pub heap: MaxHeap<TopKEntry>,
    pub packet_enumerator: &'a PacketEnumerator<'a>,
}

impl<'a> TopKPacketFinder<'a> {
    pub fn new(size: usize, packet_enumerator: &'a PacketEnumerator<'a>) -> Self {
        TopKPacketFinder {
            size,
            heap: MaxHeap::new(size, TopKEntry { packet: crate::lzma::packet::LZMAPacket::literal(), cost: 1000000.0 }),
            packet_enumerator,
        }
    }

    pub fn count(&self) -> usize {
        self.heap.count()
    }

    pub fn insert(&mut self, entry: TopKEntry) {
        if self.heap.count() < self.size {
            self.heap.insert(entry);
        } else {
            if let Some(mut max_entry) = self.heap.maximum() {
                if entry.cost < max_entry.cost {
                    // C code replace worst (which is maximum in cost) and float down
                    self.heap.store[0] = entry; // replace maximum
                    self.heap.update_maximum();
                }
            }
        }
    }

    pub fn find(&mut self, lzma_state: &LZMAState, next_packets: &[LZMAPacket]) {
        self.heap.clear();
        
        let mut entries_to_insert = Vec::new();
        
        self.packet_enumerator.for_each(lzma_state, |state, packet| {
            if lzma_packet_cmp(&packet, &next_packets[state.position]) {
                return;
            }

            let mut new_state = state.clone();
            let mut perplexity = 0;
            let start_position = new_state.position;
            
            {
                let mut enc = PerplexityEncoder::new(&mut perplexity);
                lzma_encode_packet(&mut new_state, &mut enc, packet);
            }

            let length = new_state.position - start_position;
            if length > 0 {
                let cost = (perplexity as f32) / (length as f32);
                entries_to_insert.push(TopKEntry { packet, cost });
            }
        });

        // Insert items after iteration to avoid borrow checker issues with self.heap
        for entry in entries_to_insert {
            self.insert(entry);
        }
    }

    pub fn pop(&mut self) -> Option<LZMAPacket> {
        if let Some(max_entry) = self.heap.maximum() {
            self.heap.remove_maximum();
            Some(max_entry.packet)
        } else {
            None
        }
    }
}

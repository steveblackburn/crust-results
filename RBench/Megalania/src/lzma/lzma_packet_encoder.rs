use crate::interfaces::encoder_interface::EncoderInterface;
use crate::lzma::packet::{LZMAPacket, LZMAPacketType};
use crate::lzma::state::{LZMAState, LengthProbabilityModel, DistanceProbabilityModel, NUM_POS_BITS_MAX, LOW_CODER_SYMBOLS, MID_CODER_SYMBOLS, HIGH_CODER_BITS, LOW_CODER_BITS, MID_CODER_BITS, POS_SLOT_BITS, END_POS_MODEL_INDEX, ALIGN_BITS};
use crate::lzma::probability_model::{encode_bit, encode_bit_tree, encode_bit_tree_reverse, encode_direct_bits};

#[derive(Default)]
pub struct LZMAPacketHeader {
    pub match_: bool,
    pub rep: bool,
    pub b3: bool,
    pub b4: bool,
    pub b5: bool,
}

fn lzma_encode_packet_header(lzma_state: &mut LZMAState, enc: &mut dyn EncoderInterface, head: &LZMAPacketHeader) {
    let ctx_probs = &mut lzma_state.probs.ctx_state;
    let ctx_pos_bits = 0; // todo: position context bits currently unsupported
    let ctx_state = lzma_state.ctx_state as usize;
    let ctx_pos_state = (ctx_state << NUM_POS_BITS_MAX) + ctx_pos_bits;

    encode_bit(head.match_, &mut ctx_probs.is_match[ctx_pos_state], enc);
    if !head.match_ {
        return;
    }

    encode_bit(head.rep, &mut ctx_probs.is_rep[ctx_state], enc);
    if !head.rep {
        return;
    }

    encode_bit(head.b3, &mut ctx_probs.is_rep_g0[ctx_state], enc);
    if head.b3 {
        encode_bit(head.b4, &mut ctx_probs.is_rep_g1[ctx_state], enc);
        if head.b4 {
            encode_bit(head.b5, &mut ctx_probs.is_rep_g2[ctx_state], enc);
        }
    } else {
        encode_bit(head.b4, &mut ctx_probs.is_rep0_long[ctx_pos_state], enc);
    }
}

fn lzma_encode_length(probs: &mut LengthProbabilityModel, enc: &mut dyn EncoderInterface, mut len: u32) {
    let ctx_pos_bits = 0; // todo: position context bits currently unsupported
    assert!(len >= 2);
    len -= 2;

    if len < LOW_CODER_SYMBOLS as u32 {
        encode_bit(false, &mut probs.choice_1, enc);
        encode_bit_tree(len, &mut probs.low_coder[ctx_pos_bits], LOW_CODER_BITS, enc);
    } else {
        len -= LOW_CODER_SYMBOLS as u32;
        encode_bit(true, &mut probs.choice_1, enc);
        if len < MID_CODER_SYMBOLS as u32 {
            encode_bit(false, &mut probs.choice_2, enc);
            encode_bit_tree(len, &mut probs.mid_coder[ctx_pos_bits], MID_CODER_BITS, enc);
        } else {
            len -= MID_CODER_SYMBOLS as u32;
            encode_bit(true, &mut probs.choice_2, enc);
            encode_bit_tree(len, &mut probs.high_coder, HIGH_CODER_BITS, enc);
        }
    }
}

fn get_msb32(val: u32) -> u32 {
    if val == 0 { 0 } else { 32 - val.leading_zeros() }
}

fn lzma_encode_distance(lzma_state: &mut LZMAState, enc: &mut dyn EncoderInterface, dist: u32, len: u32) {
    let mut len_ctx = (len - 2) as usize;
    if len_ctx >= 4 { // NUM_LEN_TO_POS_STATES
        len_ctx = 3;
    }

    let probs = &mut lzma_state.probs.dist;
    if dist < 4 {
        encode_bit_tree(dist, &mut probs.pos_slot_coder[len_ctx], POS_SLOT_BITS, enc);
        return;
    }

    let num_low_bits = get_msb32(dist) - 2;
    let low_bits = dist & ((1 << num_low_bits) - 1);
    let high_bits = dist >> num_low_bits;
    let pos_slot = num_low_bits * 2 + high_bits;
    encode_bit_tree(pos_slot, &mut probs.pos_slot_coder[len_ctx], POS_SLOT_BITS, enc);

    if pos_slot < END_POS_MODEL_INDEX as u32 {
        let pos_coder_ctx = (high_bits << num_low_bits) - pos_slot;
        let start_idx = pos_coder_ctx as usize;
        encode_bit_tree_reverse(low_bits, &mut probs.pos_coder[start_idx..], num_low_bits as usize, enc);
        return;
    }

    let mut num_direct_bits = num_low_bits - ALIGN_BITS as u32;
    let mut num_low_bits_align = ALIGN_BITS as u32;
    let direct_bits = low_bits >> ALIGN_BITS;
    let low_bits_align = low_bits & ((1 << num_low_bits_align) - 1);

    encode_direct_bits(direct_bits, num_direct_bits, enc);
    encode_bit_tree_reverse(low_bits_align, &mut probs.align_coder, num_low_bits_align as usize, enc);
}

fn lzma_encode_literal(lzma_state: &mut LZMAState, enc: &mut dyn EncoderInterface) {
    let head = LZMAPacketHeader { match_: false, ..Default::default() };
    lzma_encode_packet_header(lzma_state, enc, &head);

    let probs = &mut lzma_state.probs;
    let mut symbol = 1;
    let lit_ctx = 0; // todo: literal context bits currently unsupported
    let start_idx = 0x300 * lit_ctx;
    let lit_probs = &mut probs.lit[start_idx..];

    let lit = lzma_state.data[lzma_state.position];
    let mut matched = lzma_state.ctx_state >= 7;
    let mut match_byte = 0;
    if matched {
        match_byte = lzma_state.data[lzma_state.position - lzma_state.dists[0] as usize - 1];
    }

    for i in (0..8).rev() {
        let bit = ((lit >> i) & 1) != 0;
        let mut context = symbol;

        if matched {
            let match_bit = ((match_byte >> i) & 1) != 0;
            context += (1 + match_bit as usize) << 8;
            matched = match_bit == bit;
        }

        encode_bit(bit, &mut lit_probs[context], enc);
        symbol = (symbol << 1) | (bit as usize);
    }
}

fn lzma_encode_match(lzma_state: &mut LZMAState, enc: &mut dyn EncoderInterface, dist: u32, len: u32) {
    let head = LZMAPacketHeader { match_: true, rep: false, ..Default::default() };
    lzma_encode_packet_header(lzma_state, enc, &head);

    lzma_state.push_distance(dist);
    lzma_encode_length(&mut lzma_state.probs.len, enc, len);
    lzma_encode_distance(lzma_state, enc, dist, len);
}

fn lzma_encode_short_rep(lzma_state: &mut LZMAState, enc: &mut dyn EncoderInterface) {
    let head = LZMAPacketHeader { match_: true, rep: true, b3: false, b4: false, ..Default::default() };
    lzma_encode_packet_header(lzma_state, enc, &head);
}

fn lzma_encode_long_rep(lzma_state: &mut LZMAState, enc: &mut dyn EncoderInterface, dist_index: u32, len: u32) {
    let head = LZMAPacketHeader {
        match_: true,
        rep: true,
        b3: dist_index != 0,
        b4: dist_index != 1,
        b5: dist_index != 2,
    };
    lzma_encode_packet_header(lzma_state, enc, &head);

    lzma_state.promote_distance_at(dist_index as usize);
    lzma_encode_length(&mut lzma_state.probs.rep_len, enc, len);
}

pub fn lzma_encode_packet(lzma_state: &mut LZMAState, enc: &mut dyn EncoderInterface, packet: LZMAPacket) {
    let type_ = packet.packet_type;
    let len = packet.len as u32;
    let dist = packet.dist;

    match type_ {
        LZMAPacketType::Literal => {
            lzma_encode_literal(lzma_state, enc);
        }
        LZMAPacketType::Match_ => {
            lzma_encode_match(lzma_state, enc, dist, len);
        }
        LZMAPacketType::ShortRep => {
            lzma_encode_short_rep(lzma_state, enc);
        }
        LZMAPacketType::LongRep => {
            lzma_encode_long_rep(lzma_state, enc, dist, len);
        }
        LZMAPacketType::Invalid => {
            panic!("Invalid packet type in lzma_encode_packet");
        }
    }

    lzma_state.update_ctx_state(type_);
    lzma_state.position += len as usize;
}

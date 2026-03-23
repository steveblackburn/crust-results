use crate::interfaces::encoder_interface::EncoderInterface;
use crate::lzma::probability::{Prob, NUM_BIT_MODEL_TOTAL_BITS};

pub const NUM_MOVE_BITS: u32 = 5;

pub fn encode_bit(bit: bool, prob: &mut Prob, enc: &mut dyn EncoderInterface) {
    enc.encode_bit(bit, *prob);
    let mut v = *prob as u32;
    if bit {
        v -= v >> NUM_MOVE_BITS;
    } else {
        v += ((1 << NUM_BIT_MODEL_TOTAL_BITS) - v) >> NUM_MOVE_BITS;
    }
    *prob = v as Prob;
}

pub fn encode_direct_bits(bits: u32, num_bits: u32, enc: &mut dyn EncoderInterface) {
    enc.encode_direct_bits(bits, num_bits);
}

pub fn encode_bit_tree(bits: u32, probs: &mut [Prob], num_bits: usize, enc: &mut dyn EncoderInterface) {
    let mut m = 1;
    for i in (0..num_bits).rev() {
        let bit = ((bits >> i) & 1) != 0;
        encode_bit(bit, &mut probs[m], enc);
        m = (m << 1) | (bit as usize);
    }
}

pub fn encode_bit_tree_reverse(mut bits: u32, probs: &mut [Prob], num_bits: usize, enc: &mut dyn EncoderInterface) {
    let mut m = 1;
    for _ in 0..num_bits {
        let bit = (bits & 1) != 0;
        encode_bit(bit, &mut probs[m], enc);
        m = (m << 1) | (bit as usize);
        bits >>= 1;
    }
}

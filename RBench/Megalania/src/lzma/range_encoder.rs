use crate::interfaces::encoder_interface::EncoderInterface;
use crate::interfaces::output_interface::OutputInterface;
use crate::lzma::probability::{Prob, NUM_BIT_MODEL_TOTAL_BITS};

pub const TOP_MASK: u32 = 0xFF000000;

pub struct RangeEncoder<'a> {
    pub output: &'a mut dyn OutputInterface,
    pub low: u64,
    pub range: u32,
    pub cache: u8,
    pub cache_size: u64,
}

impl<'a> RangeEncoder<'a> {
    pub fn new(output: &'a mut dyn OutputInterface) -> Self {
        RangeEncoder {
            output,
            low: 0,
            range: 0xFFFFFFFF,
            cache: 0,
            cache_size: 1,
        }
    }

    fn shift_low(&mut self) {
        let high_bytes = (self.low >> 32) as u32;
        let low_bytes = (self.low & 0xFFFFFFFF) as u32;
        if low_bytes < TOP_MASK || high_bytes != 0 {
            let mut temp = self.cache;
            let mut count = self.cache_size;
            while count > 0 {
                let out_byte = temp.wrapping_add((high_bytes & 0xFF) as u8);
                self.output.write(&[out_byte]);
                temp = 0xFF;
                count -= 1;
            }
            self.cache = ((self.low >> 24) & 0xFF) as u8;
            self.cache_size = 0;
        }
        self.cache_size += 1;
        self.low = (low_bytes as u64) << 8;
    }

    pub fn flush(&mut self) {
        for _ in 0..5 {
            self.shift_low();
        }
    }
}

impl<'a> EncoderInterface for RangeEncoder<'a> {
    fn encode_bit(&mut self, bit: bool, prob: Prob) {
        let new_bound = (self.range >> NUM_BIT_MODEL_TOTAL_BITS) * (prob as u32);
        if bit {
            self.low += new_bound as u64;
            self.range -= new_bound;
        } else {
            self.range = new_bound;
        }
        while (self.range & TOP_MASK) == 0 {
            self.range <<= 8;
            self.shift_low();
        }
    }

    fn encode_direct_bits(&mut self, mut bits: u32, mut num_bits: u32) {
        while num_bits > 0 {
            let bit = (bits & (1 << (num_bits - 1))) != 0;
            self.range >>= 1;
            if bit {
                self.low += self.range as u64;
            }
            if (self.range & TOP_MASK) == 0 {
                self.range <<= 8;
                self.shift_low();
            }
            num_bits -= 1;
        }
    }
}

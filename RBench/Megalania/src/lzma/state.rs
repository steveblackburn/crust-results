use crate::lzma::probability::{Prob, PROB_INIT_VAL};

pub const NUM_POS_BITS_MAX: usize = 4;
pub const LOW_CODER_BITS: usize = 3;
pub const LOW_CODER_SYMBOLS: usize = 1 << LOW_CODER_BITS;
pub const MID_CODER_BITS: usize = 3;
pub const MID_CODER_SYMBOLS: usize = 1 << MID_CODER_BITS;
pub const HIGH_CODER_BITS: usize = 8;
pub const HIGH_CODER_SYMBOLS: usize = 1 << HIGH_CODER_BITS;

#[derive(Clone, Copy, Debug)]
pub struct LengthProbabilityModel {
    pub choice_1: Prob,
    pub choice_2: Prob,
    pub low_coder: [[Prob; 1 << LOW_CODER_BITS]; 1 << NUM_POS_BITS_MAX], // [16][8]
    pub mid_coder: [[Prob; 1 << MID_CODER_BITS]; 1 << NUM_POS_BITS_MAX], // [16][8]
    pub high_coder: [Prob; 1 << HIGH_CODER_BITS],                        // [256]
}

pub const NUM_LEN_TO_POS_STATES: usize = 4;
pub const POS_SLOT_BITS: usize = 6;
pub const ALIGN_BITS: usize = 4;
pub const END_POS_MODEL_INDEX: usize = 14;
pub const NUM_FULL_DISTANCES: usize = 1 << (END_POS_MODEL_INDEX >> 1); // 128

#[derive(Clone, Copy, Debug)]
pub struct DistanceProbabilityModel {
    pub pos_slot_coder: [[Prob; 1 << POS_SLOT_BITS]; NUM_LEN_TO_POS_STATES], // [4][64]
    pub align_coder: [Prob; 1 << ALIGN_BITS],                               // [16]
    pub pos_coder: [Prob; 1 + NUM_FULL_DISTANCES - END_POS_MODEL_INDEX],   // [115]
}

pub const NUM_STATES: usize = 12;

#[derive(Clone, Copy, Debug)]
pub struct ContextStateProbabilityModel {
    pub is_match: [Prob; NUM_STATES << NUM_POS_BITS_MAX], // 192
    pub is_rep: [Prob; NUM_STATES],
    pub is_rep_g0: [Prob; NUM_STATES],
    pub is_rep_g1: [Prob; NUM_STATES],
    pub is_rep_g2: [Prob; NUM_STATES],
    pub is_rep0_long: [Prob; NUM_STATES << NUM_POS_BITS_MAX], // 192
}

pub const LIT_PROBS_SIZE: usize = 0x300; // 768

#[derive(Clone, Copy, Debug)]
pub struct LZMAProbabilityModel {
    pub lit: [Prob; LIT_PROBS_SIZE],
    pub len: LengthProbabilityModel,
    pub rep_len: LengthProbabilityModel,
    pub dist: DistanceProbabilityModel,
    pub ctx_state: ContextStateProbabilityModel,
}

#[derive(Clone, Copy, Debug)]
pub struct LZMAProperties {
    pub lc: u8,
    pub lp: u8,
    pub pb: u8,
}

#[derive(Clone)]
pub struct LZMAState<'a> {
    pub data: &'a [u8],
    pub data_size: usize,
    pub properties: LZMAProperties,

    pub ctx_state: u8,
    pub dists: [u32; 4],
    pub probs: LZMAProbabilityModel,
    pub position: usize,
}

impl LengthProbabilityModel {
    pub fn init(&mut self) {
        self.choice_1 = PROB_INIT_VAL;
        self.choice_2 = PROB_INIT_VAL;
        for row in self.low_coder.iter_mut() { for p in row.iter_mut() { *p = PROB_INIT_VAL; } }
        for row in self.mid_coder.iter_mut() { for p in row.iter_mut() { *p = PROB_INIT_VAL; } }
        for p in self.high_coder.iter_mut() { *p = PROB_INIT_VAL; }
    }
}

impl DistanceProbabilityModel {
    pub fn init(&mut self) {
        for row in self.pos_slot_coder.iter_mut() { for p in row.iter_mut() { *p = PROB_INIT_VAL; } }
        for p in self.align_coder.iter_mut() { *p = PROB_INIT_VAL; }
        for p in self.pos_coder.iter_mut() { *p = PROB_INIT_VAL; }
    }
}

impl ContextStateProbabilityModel {
    pub fn init(&mut self) {
        for p in self.is_match.iter_mut() { *p = PROB_INIT_VAL; }
        for p in self.is_rep.iter_mut() { *p = PROB_INIT_VAL; }
        for p in self.is_rep_g0.iter_mut() { *p = PROB_INIT_VAL; }
        for p in self.is_rep_g1.iter_mut() { *p = PROB_INIT_VAL; }
        for p in self.is_rep_g2.iter_mut() { *p = PROB_INIT_VAL; }
        for p in self.is_rep0_long.iter_mut() { *p = PROB_INIT_VAL; }
    }
}

impl LZMAProbabilityModel {
    pub fn init(&mut self) {
        for p in self.lit.iter_mut() { *p = PROB_INIT_VAL; }
        self.len.init();
        self.rep_len.init();
        self.dist.init();
        self.ctx_state.init();
    }
}

impl<'a> LZMAState<'a> {
    pub fn init(&mut self, data: &'a [u8], properties: LZMAProperties) {
        self.data = data;
        self.data_size = data.len();
        self.properties = properties;
        self.position = 0;
        self.ctx_state = 0;
        self.dists = [0; 4];
        self.probs.init();
    }

    pub fn update_ctx_state(&mut self, packet_type: crate::lzma::packet::LZMAPacketType) {
        use crate::lzma::packet::LZMAPacketType;
        let mut ctx_state = self.ctx_state;
        match packet_type {
            LZMAPacketType::Literal => {
                if ctx_state < 4 {
                    ctx_state = 0;
                } else if ctx_state < 10 {
                    ctx_state -= 3;
                } else {
                    ctx_state -= 6;
                }
            }
            LZMAPacketType::Match_ => {
                ctx_state = if ctx_state < 7 { 7 } else { 10 };
            }
            LZMAPacketType::ShortRep => {
                ctx_state = if ctx_state < 7 { 9 } else { 11 };
            }
            LZMAPacketType::LongRep => {
                ctx_state = if ctx_state < 7 { 8 } else { 11 };
            }
            LZMAPacketType::Invalid => {
                panic!("Invalid packet type in update_ctx_state");
            }
        }
        self.ctx_state = ctx_state;
    }

    pub fn push_distance(&mut self, dist: u32) {
        self.dists[3] = self.dists[2];
        self.dists[2] = self.dists[1];
        self.dists[1] = self.dists[0];
        self.dists[0] = dist;
    }

    pub fn promote_distance_at(&mut self, dist_index: usize) {
        assert!(dist_index < 4);
        let dist = self.dists[dist_index];
        if dist_index > 2 {
            self.dists[3] = self.dists[2];
        }
        if dist_index > 1 {
            self.dists[2] = self.dists[1];
        }
        if dist_index > 0 {
            self.dists[1] = self.dists[0];
        }
        self.dists[0] = dist;
    }
}

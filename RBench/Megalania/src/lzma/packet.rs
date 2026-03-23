#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u8)]
pub enum LZMAPacketType {
    Invalid = 0,
    Literal = 1,
    Match_ = 2,
    ShortRep = 3,
    LongRep = 4,
}

#[derive(Clone, Copy, Debug)]
pub struct LZMAPacket {
    pub packet_type: LZMAPacketType,
    pub dist: u32,
    pub len: u16,
}

impl LZMAPacket {
    pub fn literal() -> Self {
        LZMAPacket { packet_type: LZMAPacketType::Literal, dist: 0, len: 1 } // wait, len for literal is 1 in LZMA generally !
    }

    pub fn match_packet(dist: u32, len: u16) -> Self {
        LZMAPacket { packet_type: LZMAPacketType::Match_, dist, len }
    }

    pub fn short_rep_packet() -> Self {
        LZMAPacket { packet_type: LZMAPacketType::ShortRep, dist: 0, len: 1 }
    }

    pub fn long_rep_packet(dist_index: u32, len: u16) -> Self {
        LZMAPacket { packet_type: LZMAPacketType::LongRep, dist: dist_index, len }
    }
}

pub fn lzma_packet_cmp(a: &LZMAPacket, b: &LZMAPacket) -> bool {
    a.packet_type == b.packet_type && a.dist == b.dist && a.len == b.len
}

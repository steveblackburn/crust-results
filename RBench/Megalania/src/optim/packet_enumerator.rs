use crate::lzma::state::LZMAState;
use crate::lzma::packet::LZMAPacket;
use crate::substring_enumerator::SubstringEnumerator;

pub const MIN_SUBSTRING: usize = 2;
pub const MAX_SUBSTRING: usize = 273;

pub struct PacketEnumerator<'a> {
    pub data: &'a [u8],
    pub substring_enumerator: SubstringEnumerator<'a>,
}

impl<'a> PacketEnumerator<'a> {
    pub fn new(data: &'a [u8]) -> Option<Self> {
        let substring_enumerator = SubstringEnumerator::new(data, MIN_SUBSTRING, MAX_SUBSTRING)?;
        Some(PacketEnumerator {
            data,
            substring_enumerator,
        })
    }

    pub fn for_each<F>(&self, lzma_state: &LZMAState, mut callback: F)
    where
        F: FnMut(&LZMAState, LZMAPacket),
    {
        assert!(std::ptr::eq(self.data.as_ptr(), lzma_state.data.as_ptr()));

        callback(lzma_state, LZMAPacket::literal());

        if lzma_state.position > 0 {
            let rep0_dist = lzma_state.dists[0] as usize;
            if lzma_state.position > rep0_dist {
                let rep0_position = lzma_state.position - rep0_dist - 1;
                if self.data[lzma_state.position] == self.data[rep0_position] {
                    callback(lzma_state, LZMAPacket::short_rep_packet());
                }
            }
        }

        self.substring_enumerator.for_each(lzma_state.position, |offset, length| {
            let dist = lzma_state.position - offset - 1;
            callback(lzma_state, LZMAPacket::match_packet(dist as u32, length as u16));
            for i in 0..4 {
                if dist == lzma_state.dists[i] as usize {
                    callback(lzma_state, LZMAPacket::long_rep_packet(i as u32, length as u16));
                }
            }
        });
    }
}

use crate::lzma::packet::{LZMAPacket};

pub struct PacketSlab {
    pub data_size: usize,
    pub packets: Vec<LZMAPacket>,
}

impl PacketSlab {
    pub fn new(data_size: usize) -> Self {
        // C code maps anonymously, but Vec in Rust is standard fast heap
        let mut packets = Vec::with_capacity(data_size);
        for _ in 0..data_size {
            packets.push(LZMAPacket::literal());
        }
        PacketSlab {
            data_size,
            packets,
        }
    }

    pub fn size(&self) -> usize {
        self.data_size
    }

    pub fn count(&self) -> usize {
        let mut position = 0;
        let mut count = 0;
        while position < self.data_size {
            count += 1;
            position += self.packets[position].len as usize;
        }
        count
    }

    pub fn packets_mut(&mut self) -> &mut [LZMAPacket] {
        &mut self.packets
    }

    pub fn packets(&self) -> &[LZMAPacket] {
        &self.packets
    }
}

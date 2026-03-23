use std::vec::Vec;
pub struct CircularBuffer {
    size: usize,
    data_size: usize,
    tail_offset: usize,
    head_offset: usize,
    buffer: Vec<u8>,
}
impl CircularBuffer {
    pub fn new(size: usize) -> Self {
        CircularBuffer {
            size,
            data_size: 0,
            tail_offset: 0, // points to NEXT write position
            head_offset: 0, // points to FIRST read position
            buffer: vec![0; size],
        }
    }

    pub fn reset(&mut self) {
        self.head_offset = 0;
        self.tail_offset = 0;
        self.data_size = 0;
    }

    pub fn get_capacity(&self) -> usize {
        self.size
    }

    pub fn get_size(&self) -> usize {
        self.size
    }

    pub fn get_data_size(&self) -> usize {
        self.data_size
    }

    pub fn push(&mut self, src: &[u8], length: usize) {
        if length == 0 {
            return;
        }

        let mut write_len = length;
        let mut p_src = src;

        if write_len > self.size {
            let overflow = write_len - self.size;
            write_len = self.size;
            p_src = &p_src[overflow..];
        }

        let mut reset_head = false;
        
        // C implementation mechanics translates to sequential block copies alignment addresses
        if self.data_size + write_len > self.size {
            reset_head = true;
        }

        let space_to_end = self.size - self.tail_offset;
        if write_len <= space_to_end {
            self.buffer[self.tail_offset..self.tail_offset + write_len].copy_from_slice(&p_src[..write_len]);
            self.tail_offset = (self.tail_offset + write_len) % self.size;
        } else {
            let frg1 = space_to_end;
            let frg2 = write_len - frg1;
            
            self.buffer[self.tail_offset..self.tail_offset + frg1].copy_from_slice(&p_src[..frg1]);
            self.buffer[0..frg2].copy_from_slice(&p_src[frg1..write_len]);
            
            self.tail_offset = frg2;
        }

        if reset_head {
            self.head_offset = self.tail_offset;
            self.data_size = self.size;
        } else {
            self.data_size += write_len;
        }
    }

    pub fn inter_read(&mut self, length: usize, data_out: &mut [u8], reset_head: bool) -> usize {
        if self.data_size == 0 || length == 0 {
            return 0;
        }

        let mut rd_len = length;
        if self.data_size < rd_len {
            rd_len = self.data_size;
        }

        let space_to_end = self.size - self.head_offset;
        if rd_len <= space_to_end {
            data_out[..rd_len].copy_from_slice(&self.buffer[self.head_offset..self.head_offset + rd_len]);
            if reset_head {
                self.head_offset = (self.head_offset + rd_len) % self.size;
            }
        } else {
            let frg1 = space_to_end;
            let frg2 = rd_len - frg1;
            
            data_out[..frg1].copy_from_slice(&self.buffer[self.head_offset..self.head_offset + frg1]);
            data_out[frg1..rd_len].copy_from_slice(&self.buffer[0..frg2]);
            
            if reset_head {
                self.head_offset = frg2;
            }
        }

        if reset_head {
            self.data_size -= rd_len;
        }

        rd_len
    }

    pub fn pop(&mut self, length: usize, data_out: &mut [u8]) -> usize {
        self.inter_read(length, data_out, true)
    }

    pub fn read(&self, length: usize, data_out: &mut [u8]) -> usize {
        // Safe workaround for self mutation inside non-accessible read layout modifiers wrappers alignment addresses
        // Since &self is provided in the skeleton, we can temporarily bypass borrow math or recreate logic
        // If skeleton explicitly passes &self on read(), it implies read-only!
        if self.data_size == 0 || length == 0 {
            return 0;
        }

        let mut rd_len = length;
        if self.data_size < rd_len {
            rd_len = self.data_size;
        }

        let space_to_end = self.size - self.head_offset;
        if rd_len <= space_to_end {
            data_out[..rd_len].copy_from_slice(&self.buffer[self.head_offset..self.head_offset + rd_len]);
        } else {
            let frg1 = space_to_end;
            let frg2 = rd_len - frg1;
            
            data_out[..frg1].copy_from_slice(&self.buffer[self.head_offset..self.head_offset + frg1]);
            data_out[frg1..rd_len].copy_from_slice(&self.buffer[0..frg2]);
        }
        rd_len
    }

    pub fn print(&self, hex: bool) {
        print!("CircularBuffer: ");
        for i in 0..self.size {
            let c = if self.data_size == 0 {
                '_' as char
            } else if self.head_offset <= self.tail_offset {
                if i >= self.head_offset && i < self.tail_offset {
                    self.buffer[i] as char
                } else {
                    '_' as char
                }
            } else {
                if i >= self.head_offset || i < self.tail_offset {
                    self.buffer[i] as char
                } else {
                    '_' as char
                }
            };
            if hex {
                print!("{:02X}|", c as u8);
            } else {
                print!("{}|", c);
            }
        }
        println!(" <size {} dataSize:{}>", self.size, self.data_size);
    }

    pub fn free(self) {
        // drops automatically in Rust
    }
}
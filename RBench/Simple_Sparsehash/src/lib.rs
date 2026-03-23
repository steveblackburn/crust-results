pub const GROUP_SIZE: usize = 48;
pub const STARTING_SIZE: usize = 32;
pub const RESIZE_PERCENT: f32 = 0.80;

pub const BITCHUNK_SIZE: usize = 32; // sizeof(uint32_t) * 8
pub const BITMAP_SIZE: usize = (GROUP_SIZE - 1) / BITCHUNK_SIZE + 1;

#[derive(Clone)]
pub struct SparseBucket {
    pub key: String,
    pub val: Vec<u8>,
    pub hash: u64,
}

pub struct SparseArrayGroup {
    pub count: u32,
    pub elem_size: usize,
    pub group: Vec<u8>, // packed storage
    pub bitmap: [u32; 2],
}

impl SparseArrayGroup {
    pub fn new(elem_size: usize) -> Self {
        SparseArrayGroup {
            count: 0,
            elem_size,
            group: Vec::new(),
            bitmap: [0; 2],
        }
    }

    pub fn full_elem_size(&self) -> usize {
        self.elem_size + std::mem::size_of::<usize>()
    }

    pub fn position_to_offset(&self, position: u32) -> usize {
        let mut retval = 0;
        let mut pos = position as usize;
        let mut bitmap_iter = 0;

        while pos >= BITCHUNK_SIZE {
            retval += self.bitmap[bitmap_iter].count_ones();
            pos -= BITCHUNK_SIZE;
            bitmap_iter += 1;
        }

        let remainder_mask = (1 << pos) - 1;
        retval += (self.bitmap[bitmap_iter] & remainder_mask).count_ones();

        retval as usize
    }

    pub fn is_occupied(&self, position: u32) -> bool {
        let charbit = (position as usize) >> 5;
        let modbit = 1 << ((position as usize) & 31);
        (self.bitmap[charbit] & modbit) != 0
    }

    pub fn set_occupied(&mut self, position: u32) {
        let charbit = (position as usize) >> 5;
        let modbit = 1 << ((position as usize) & 31);
        self.bitmap[charbit] |= modbit;
    }

    pub fn set(&mut self, position: u32, val: &[u8]) -> bool {
        if val.len() > self.elem_size {
            return false;
        }

        let offset = self.position_to_offset(position);
        let full_size = self.full_elem_size();

        if !self.is_occupied(position) {
            // Expand vector to accommodate the new element segment
            let insert_pos = offset * full_size;
            self.group.resize(self.group.len() + full_size, 0);

            // Shift elements over
            let group_len = self.group.len();
            if insert_pos < group_len - full_size {
                self.group.copy_within(insert_pos..(group_len - full_size), insert_pos + full_size);
            }

            self.count += 1;
            self.set_occupied(position);
        }

        let start = offset * full_size;
        let vlen = val.len();

        // Write size header
        self.group[start..start + std::mem::size_of::<usize>()].copy_from_slice(&vlen.to_ne_bytes());

        // Write value content
        let val_start = start + std::mem::size_of::<usize>();
        self.group[val_start..val_start + vlen].copy_from_slice(val);

        true
    }

    pub fn get(&self, position: u32) -> Option<&[u8]> {
        if !self.is_occupied(position) {
            return None;
        }

        let offset = self.position_to_offset(position);
        let full_size = self.full_elem_size();
        let start = offset * full_size;

        let mut size_bytes = [0u8; std::mem::size_of::<usize>()];
        size_bytes.copy_from_slice(&self.group[start..start + std::mem::size_of::<usize>()]);
        let vlen = usize::from_ne_bytes(size_bytes);

        if vlen == 0 {
            return None;
        }

        let val_start = start + std::mem::size_of::<usize>();
        Some(&self.group[val_start..val_start + vlen])
    }
}

pub struct SparseArray {
    pub maximum: usize,
    pub groups: Vec<SparseArrayGroup>,
}

impl SparseArray {
    pub fn new(element_size: usize, maximum: usize) -> Self {
        let max_groups = (maximum - 1) / GROUP_SIZE + 1;
        let mut groups = Vec::with_capacity(max_groups);
        for _ in 0..max_groups {
            groups.push(SparseArrayGroup::new(element_size));
        }
        SparseArray { maximum, groups }
    }

    pub fn set(&mut self, i: u32, val: &[u8]) -> bool {
        if i as usize > self.maximum {
            return false;
        }
        let group_idx = (i as usize) / GROUP_SIZE;
        let position = i % (GROUP_SIZE as u32);
        self.groups[group_idx].set(position, val)
    }

    pub fn get(&self, i: u32) -> Option<&[u8]> {
        if i as usize > self.maximum {
            return None;
        }
        let group_idx = (i as usize) / GROUP_SIZE;
        let position = i % (GROUP_SIZE as u32);
        self.groups[group_idx].get(position)
    }
}

pub mod dict;
pub use dict::SparseDict;

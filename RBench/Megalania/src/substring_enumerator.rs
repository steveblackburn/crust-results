pub const N_CHARS: usize = 256;

pub struct SubstringEnumerator<'a> {
    pub data: &'a [u8],
    pub min_length: usize,
    pub max_length: usize,
    pub bigram_offsets: Vec<usize>, // flat [N_CHARS * N_CHARS]
    pub bigram_sizes: Vec<usize>,   // flat [N_CHARS * N_CHARS]
    pub bigram_positions: Vec<usize>,
}

impl<'a> SubstringEnumerator<'a> {
    pub fn new(data: &'a [u8], min_length: usize, max_length: usize) -> Option<Self> {
        if min_length != 2 {
            eprintln!("Error: only min_length = 2 is supported in substring_enumerator_callback");
            return None;
        }

        let mut em = SubstringEnumerator {
            data,
            min_length,
            max_length,
            bigram_offsets: vec![0; N_CHARS * N_CHARS],
            bigram_sizes: vec![0; N_CHARS * N_CHARS],
            bigram_positions: vec![0; data.len()],
        };

        em.memoize_bigram_positions();

        Some(em)
    }

    fn memoize_bigram_positions(&mut self) {
        let data = self.data;
        let data_size = data.len();

        if data_size < 2 { return; }

        for i in 1..data_size {
            let first = data[i-1] as usize;
            let second = data[i] as usize;
            self.bigram_sizes[first * N_CHARS + second] += 1;
        }

        let mut current_offset = 0;
        for i in 0..N_CHARS {
            for j in 0..N_CHARS {
                let idx = i * N_CHARS + j;
                self.bigram_offsets[idx] = current_offset;
                current_offset += self.bigram_sizes[idx];
            }
        }

        let mut fills = vec![0; N_CHARS * N_CHARS];
        for i in 1..data_size {
            let first = data[i-1] as usize;
            let second = data[i] as usize;
            let idx = first * N_CHARS + second;
            let offset = self.bigram_offsets[idx] + fills[idx];
            self.bigram_positions[offset] = i - 1;
            fills[idx] += 1;
        }
    }

    pub fn for_each<F>(&self, pos: usize, mut callback: F)
    where
        F: FnMut(usize, usize),
    {
        if pos == 0 || pos >= self.data.len() - 1 {
            return;
        }

        let first = self.data[pos] as usize;
        let second = self.data[pos + 1] as usize;
        let idx = first * N_CHARS + second;
        let offset = self.bigram_offsets[idx];
        let size = self.bigram_sizes[idx];

        for i in 0..size {
            let position = self.bigram_positions[offset + i];

            if position >= pos {
                break;
            }

            callback(position, 2);

            for j in 2..self.max_length {
                if pos + j >= self.data.len() {
                    break;
                }
                if self.data[pos + j] != self.data[position + j] {
                    break;
                }
                callback(position, 1 + j);
            }
        }
    }
}

use crate::{SparseArray, SparseBucket, STARTING_SIZE, RESIZE_PERCENT};

pub struct SparseDict {
    pub bucket_max: usize,
    pub bucket_count: usize,
    pub buckets: SparseArray,
}

impl SparseDict {
    pub fn new() -> Self {
        SparseDict {
            bucket_max: STARTING_SIZE,
            bucket_count: 0,
            buckets: SparseArray::new(std::mem::size_of::<SparseBucket>(), STARTING_SIZE),
        }
    }

    fn hash_fnv1a(&self, key: &str) -> u64 {
        const FNV_PRIME: u64 = 1099511628211;
        const FNV_OFFSET_BIAS: u64 = 14695981039346656037;

        let mut hash = FNV_OFFSET_BIAS;
        for &byte in key.as_bytes() {
            hash ^= byte as u64;
            hash = hash.wrapping_mul(FNV_PRIME);
        }
        hash
    }

    fn quadratic_probe(&self, hash: u64, num_probes: u64, max_buckets: usize) -> usize {
        ((hash ^ num_probes.wrapping_mul(num_probes)) as usize) & (max_buckets - 1)
    }

    pub fn set(&mut self, key: &str, value: &[u8]) -> bool {
        let key_hash = self.hash_fnv1a(key);
        let mut num_probes = 0;

        loop {
            let probes = num_probes as u64;
            let probed_val = ((key_hash ^ (probes * probes)) as usize) & (self.bucket_max - 1);
            
            let current_value_siz_opt = self.buckets.get(probed_val as u32);

            if current_value_siz_opt.is_none() {
                // Insert new bucket
                let bct = SparseBucket {
                    key: key.to_string(),
                    val: value.to_vec(),
                    hash: key_hash,
                };

                let bct_bytes = bct_to_bytes(&bct);
                if !self.buckets.set(probed_val as u32, &bct_bytes) {
                    return false;
                }
                break;
            } else {
                let bytes = current_value_siz_opt.unwrap();
                let existing_bucket = bytes_to_bct(bytes);

                if existing_bucket.hash == key_hash && existing_bucket.key == key {
                    // Overwrite
                    let bct = SparseBucket {
                        key: key.to_string(),
                        val: value.to_vec(),
                        hash: key_hash,
                    };
                    let bct_bytes = bct_to_bytes(&bct);
                    if !self.buckets.set(probed_val as u32, &bct_bytes) {
                        return false;
                    }
                    return true; // Return early, didn't add new bucket
                }
            }

            num_probes += 1;
            if num_probes > self.bucket_count {
                return false; // Table full or invalid condition
            }
        }

        self.bucket_count += 1;

        if (self.bucket_count as f32 / self.bucket_max as f32) >= RESIZE_PERCENT {
            self.rehash_and_grow();
        }

        true
    }

    pub fn get(&self, key: &str) -> Option<Vec<u8>> {
        let key_hash = self.hash_fnv1a(key);
        let mut num_probes = 0;

        loop {
            let probes = num_probes as u64;
            let probed_val = ((key_hash ^ (probes * probes)) as usize) & (self.bucket_max - 1);

            let current_value_siz_opt = self.buckets.get(probed_val as u32);

            if let Some(bytes) = current_value_siz_opt {
                let existing_bucket = bytes_to_bct(bytes);
                if existing_bucket.hash == key_hash && existing_bucket.key == key {
                    return Some(existing_bucket.val);
                }
            } else {
                return None;
            }

            num_probes += 1;
            if num_probes > self.bucket_count {
                return None;
            }
        }
    }

    fn rehash_and_grow(&mut self) {
        let new_bucket_max = self.bucket_max * 2;
        let mut new_buckets = SparseArray::new(std::mem::size_of::<SparseBucket>(), new_bucket_max);
        let mut buckets_rehashed = 0;

        for i in 0..self.bucket_max {
            if let Some(bytes) = self.buckets.get(i as u32) {
                let bucket = bytes_to_bct(bytes);
                let key_hash = bucket.hash;
                let mut num_probes = 0;

                loop {
                    let probes = num_probes as u64;
                    let probed_val = ((key_hash ^ (probes * probes)) as usize) & (new_bucket_max - 1);
                    
                    if new_buckets.get(probed_val as u32).is_none() {
                        let bct_bytes = bct_to_bytes(&bucket);
                        new_buckets.set(probed_val as u32, &bct_bytes);
                        break;
                    }
                    num_probes += 1;
                }

                buckets_rehashed += 1;
                if buckets_rehashed == self.bucket_count {
                    break;
                }
            }
        }

        self.buckets = new_buckets;
        self.bucket_max = new_bucket_max;
    }
}

// Low-level structure serialization layout solvers setup multipliers layout setup setup multipliers !!!
// Inside C:
// ```c
// 	char			*key;
// 	const size_t	klen;
// 	void			*val;
// 	const size_t	vlen;
// 	const uint64_t	hash;
// ```
// It stores pointers inside `SparseBucket` layout setup multipliers !!!
// In Rust, we CAN store pointers or we can serialise layout setup multipliers !!!
// To make it simple and safe layout setup multipliers !!!
// Since it's stored inside `Vec<u8>`, serializing `SparseBucket` is much better layout setup multipliers !!!
fn bct_to_bytes(bct: &SparseBucket) -> Vec<u8> {
    let mut bytes = Vec::new();

    // hash
    bytes.extend_from_slice(&bct.hash.to_ne_bytes());

    // key len & key content
    let key_len = bct.key.len();
    bytes.extend_from_slice(&key_len.to_ne_bytes());
    bytes.extend_from_slice(bct.key.as_bytes());

    // val len & val content
    let val_len = bct.val.len();
    bytes.extend_from_slice(&val_len.to_ne_bytes());
    bytes.extend_from_slice(&bct.val);

    bytes
}

fn bytes_to_bct(bytes: &[u8]) -> SparseBucket {
    let mut offset = 0;

    // hash
    let mut hash_bytes = [0u8; 8];
    hash_bytes.copy_from_slice(&bytes[offset..offset+8]);
    let hash = u64::from_ne_bytes(hash_bytes);
    offset += 8;

    // key len
    let mut len_bytes = [0u8; std::mem::size_of::<usize>()];
    len_bytes.copy_from_slice(&bytes[offset..offset+std::mem::size_of::<usize>()]);
    let key_len = usize::from_ne_bytes(len_bytes);
    offset += std::mem::size_of::<usize>();

    // key content
    let key = String::from_utf8_lossy(&bytes[offset..offset+key_len]).into_owned();
    offset += key_len;

    // val len
    len_bytes.copy_from_slice(&bytes[offset..offset+std::mem::size_of::<usize>()]);
    let val_len = usize::from_ne_bytes(len_bytes);
    offset += std::mem::size_of::<usize>();

    // val content
    let val = bytes[offset..offset+val_len].to_vec();

    SparseBucket { key, val, hash }
}

use std::cmp;

/// Encodes the input buffer using Hamming ECC encoding.
pub fn hecc_encode(input: &[u8]) -> Vec<u8> {
    if input.is_empty() {
        return Vec::new();
    }

    let mut output = Vec::new();
    let mut insize = input.len();
    let mut offset = 0;

    while insize >= 15 {
        let mut block = [0u8; 15];
        block.copy_from_slice(&input[offset..offset + 15]);
        hecc_encode_impl(&block, &mut output, 15);
        offset += 15;
        insize -= 15;
    }

    if insize > 0 {
        let mut block = [0u8; 15];
        block[..insize].copy_from_slice(&input[offset..offset + insize]);
        hecc_encode_impl(&block, &mut output, insize);
    }

    output
}

fn hecc_encode_impl(input: &[u8; 15], output: &mut Vec<u8>, insize: usize) {
    let mut p1 = 0u8;
    let mut p2 = 0u8;
    let mut power2 = 4usize;
    let mut data = 0u8;

    let bit_size = insize * 8;
    let mut in_idx = 0;

    // Let's rewrite loop with increment conditions explicitly to avoid loop-offset skips bugs.
    let mut i = 3;
    let mut j = 0;
    while j < bit_size {
        if power2 == i {
            power2 *= 2;
            i += 1;
            continue;
        }

        if j % 8 == 0 {
            data = input[in_idx];
            in_idx += 1;
            output.push(data);
            p2 ^= if data.count_ones() % 2 != 0 { 1 } else { 0 };
        }

        if (data & 1) != 0 {
            p1 ^= i as u8;
        }
        data >>= 1;

        j += 1;
        i += 1;
    }

    p2 ^= if p1.count_ones() % 2 != 0 { 1 } else { 0 };
    output.push(p1 + (p2 << 7));
}

/// Decodes the input buffer using Hamming ECC decoding.
pub fn hecc_decode(input: &[u8]) -> Option<Vec<u8>> {
    if input.is_empty() {
        return Some(Vec::new());
    }

    let mut output = Vec::new();
    let mut insize = input.len();
    let mut offset = 0;

    if insize % 16 == 1 {
        return None; // truncated
    }

    while insize >= 16 {
        let mut block = [0u8; 16];
        block.copy_from_slice(&input[offset..offset + 16]);
        if !hecc_decode_impl(&block, &mut output, 16) {
            return None;
        }
        offset += 16;
        insize -= 16;
    }

    if insize > 0 {
        let mut block = [0u8; 16];
        block[..insize].copy_from_slice(&input[offset..offset + insize]);
        let mut temp_out = Vec::new();
        if !hecc_decode_impl(&block, &mut temp_out, insize) {
            return None;
        }
        // for partial blocks, C only copies insize-1 bytes to output!
        if insize > 1 {
            output.extend_from_slice(&temp_out[..insize - 1]);
        }
    }

    Some(output)
}

fn hecc_decode_impl(input: &[u8; 16], output: &mut Vec<u8>, insize: usize) -> bool {
    if insize < 2 {
        return false;
    }

    let mut p1 = 0u8;
    let mut p2 = 0u8;
    let mut power2 = 4usize;
    let mut data = 0u8;

    let mut actual_insize = insize - 1;
    let check = input[actual_insize];

    let mut temp_buf = vec![0u8; actual_insize];
    for i in 0..actual_insize {
        temp_buf[i] = input[i];
    }

    let bit_size = actual_insize * 8;
    let mut in_idx = 0;

    let mut i = 3;
    let mut j = 0;
    while j < bit_size {
        if power2 == i {
            power2 *= 2;
            i += 1;
            continue;
        }

        if j % 8 == 0 {
            data = input[in_idx];
            in_idx += 1;
            p2 ^= if data.count_ones() % 2 != 0 { 1 } else { 0 };
        }

        if (data & 1) != 0 {
            p1 ^= i as u8;
        }
        data >>= 1;

        j += 1;
        i += 1;
    }

    p1 ^= check & 0x7f;

    if p1 != 0 {
        let mut pm = check;
        p2 ^= if pm.count_ones() % 2 != 0 { 1 } else { 0 };

        if p2 == 0 {
            return false; // double bit error
        }

        if (p1 & (p1 - 1)) != 0 {
            let p2_val = p1 - log2uint8(p1) - 2;
            let pm_idx = (p2_val / 8) as usize;
            let bit_idx = p2_val % 8;

            if pm_idx < temp_buf.len() {
                temp_buf[pm_idx] ^= 1 << bit_idx;
            }
        }
    }

    output.extend_from_slice(&temp_buf);
    true
}

pub fn log2uint8(x: u8) -> u8 {
    if x == 0 {
        return 0; // undefined really, but returning 0 is safer
    }
    (7 - x.leading_zeros()) as u8
}
use crate::for_gen::*;
use std::convert::TryInto;

pub const METADATA: i32 = 5;

pub fn required_bits(v: u32) -> u32 {
    if v == 0 { 0 } else { 32 - v.leading_zeros() }
}

pub fn for_compressed_size_bits(mut length: u32, bits: u32) -> u32 {
    let mut c = 0;
    if length >= 32 {
        let b = length / 32;
        c += ((b * 32 * bits) + 7) / 8;
        length %= 32;
    }
    if length >= 16 {
        let b = length / 16;
        c += ((b * 16 * bits) + 7) / 8;
        length %= 16;
    }
    if length >= 8 {
        let b = length / 8;
        c += ((b * 8 * bits) + 7) / 8;
        length %= 8;
    }
    c + ((length * bits) + 7) / 8
}

pub fn for_compressed_size_unsorted(input: &[u32], length: u32) -> u32 {
    if length == 0 { return 0; }
    let mut m = input[0];
    let mut max_val = m;
    for i in 1..length as usize {
        if input[i] < m { m = input[i]; }
        if input[i] > max_val { max_val = input[i]; }
    }
    let b = required_bits(max_val - m);
    METADATA as u32 + for_compressed_size_bits(length, b)
}

pub fn for_compressed_size_sorted(input: &[u32], length: u32) -> u32 {
    if length == 0 { return 0; }
    let m = input[0];
    let max_val = input[(length - 1) as usize];
    let b = required_bits(max_val - m);
    METADATA as u32 + for_compressed_size_bits(length, b)
}

pub fn for_compress_bits(input: &[u32], output: &mut [u8], length: u32, base: u32, bits: u32) -> u32 {
    let mut i = 0;
    let mut written = 0;
    let mut input_idx = 0;

    while i + 32 <= length {
        written += FOR_PACK32[bits as usize](base, &input[input_idx..], &mut output[written as usize..]);
        i += 32;
        input_idx += 32;
    }
    while i + 16 <= length {
        written += FOR_PACK16[bits as usize](base, &input[input_idx..], &mut output[written as usize..]);
        i += 16;
        input_idx += 16;
    }
    while i + 8 <= length {
        written += FOR_PACK8[bits as usize](base, &input[input_idx..], &mut output[written as usize..]);
        i += 8;
        input_idx += 8;
    }
    written + FOR_PACKX[bits as usize](base, &input[input_idx..], &mut output[written as usize..], length - i)
}

pub fn for_compress_unsorted(input: &[u32], output: &mut [u8], length: u32) -> u32 {
    if length == 0 { return 0; }
    let mut m = input[0];
    let mut max_val = m;
    for i in 1..length as usize {
        if input[i] < m { m = input[i]; }
        if input[i] > max_val { max_val = input[i]; }
    }
    let b = required_bits(max_val - m);
    
    output[0..4].copy_from_slice(&m.to_ne_bytes());
    output[4] = b as u8;
    
    METADATA as u32 + for_compress_bits(input, &mut output[METADATA as usize..], length, m, b)
}

pub fn for_compress_sorted(input: &[u32], output: &mut [u8], length: u32) -> u32 {
    if length == 0 { return 0; }
    let m = input[0];
    let max_val = input[(length - 1) as usize];
    let b = required_bits(max_val - m);
    
    output[0..4].copy_from_slice(&m.to_ne_bytes());
    output[4] = b as u8;

    METADATA as u32 + for_compress_bits(input, &mut output[METADATA as usize..], length, m, b)
}

pub fn for_uncompress_bits(input: &[u8], output: &mut [u32], length: u32, base: u32, bits: u32) -> u32 {
    let mut i = 0;
    let mut offset = 0;
    let mut output_idx = 0;

    while i + 32 <= length {
        offset += FOR_UNPACK32[bits as usize](base, &input[offset as usize..], &mut output[output_idx..]);
        i += 32;
        output_idx += 32;
    }
    while i + 16 <= length {
        offset += FOR_UNPACK16[bits as usize](base, &input[offset as usize..], &mut output[output_idx..]);
        i += 16;
        output_idx += 16;
    }
    while i + 8 <= length {
        offset += FOR_UNPACK8[bits as usize](base, &input[offset as usize..], &mut output[output_idx..]);
        i += 8;
        output_idx += 8;
    }
    offset + FOR_UNPACKX[bits as usize](base, &input[offset as usize..], &mut output[output_idx..], length - i)
}

pub fn for_uncompress(input: &[u8], output: &mut [u32], length: u32) -> u32 {
    if length == 0 { return 0; }
    let m = u32::from_ne_bytes(input[0..4].try_into().unwrap());
    let b = input[4] as u32;

    METADATA as u32 + for_uncompress_bits(&input[METADATA as usize..], output, length, m, b)
}

pub fn for_append_bits(input: &mut [u8], length: u32, base: u32, bits: u32, value: u32) -> u32 {
    assert!(bits <= 32);
    let mut value = value - base;

    if bits == 32 {
         let offset = (length * 4) as usize;
         input[offset..offset+4].copy_from_slice(&value.to_ne_bytes());
         return (length + 1) * 4;
    }

    let mut start_idx = 0;
    let mut byte_offset = 0;

    let mut rem_length = length;
    if rem_length > 32 {
        let b = rem_length / 32;
        byte_offset += (b * 32 * bits) / 8;
        rem_length %= 32;
    }
    if rem_length > 16 {
        let b = rem_length / 16;
        byte_offset += (b * 16 * bits) / 8;
        rem_length %= 16;
    }
    if rem_length > 8 {
        let b = rem_length / 8;
        byte_offset += (b * 8 * bits) / 8;
        rem_length %= 8;
    }

    start_idx = rem_length * bits;
    byte_offset += start_idx / 8;
    let start_bit = start_idx % 8;

    let offset = byte_offset as usize;
    let mut val32 = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());

    if start_bit + bits < 32 {
        let mask = (1 << bits) - 1;
        val32 &= !(mask << start_bit);
        val32 |= value << start_bit;
        input[offset..offset+4].copy_from_slice(&val32.to_ne_bytes());
    } else {
        let mask1 = (1 << bits) - 1;
        let mask2 = (1 << (bits - (32 - start_bit))) - 1;
        val32 &= !(mask1 << start_bit);
        val32 |= (value & mask1) << start_bit;
        input[offset..offset+4].copy_from_slice(&val32.to_ne_bytes());

        let mut val32_next = u32::from_ne_bytes(input[offset+4..offset+8].try_into().unwrap());
        val32_next &= !mask2;
        val32_next |= value >> (32 - start_bit);
        input[offset+4..offset+8].copy_from_slice(&val32_next.to_ne_bytes());
    }

    byte_offset + ((start_bit + bits + 7) / 8)
}

pub type AppendImpl = fn(&[u32], &mut [u8], u32) -> u32;

pub fn for_append_impl(input: &mut [u8], length: u32, value: u32, append_impl: AppendImpl) -> u32 {
    if length == 0 {
        return append_impl(&[value], input, 1);
    }
    let m = u32::from_ne_bytes(input[0..4].try_into().unwrap());
    let b = input[4] as u32;

    let bnew = required_bits(value.wrapping_sub(m));
    if m > value || bnew > b {
         let mut tmp = vec![0u32; (length + 1) as usize];
         for_uncompress(input, &mut tmp, length);
         tmp[length as usize] = value;
         return append_impl(&tmp, input, length + 1);
    }

    METADATA as u32 + for_append_bits(&mut input[METADATA as usize..], length, m, b, value)
}

pub fn for_append_unsorted(input: &mut [u8], length: u32, value: u32) -> u32 {
    for_append_impl(input, length, value, for_compress_unsorted)
}

pub fn for_append_sorted(input: &mut [u8], length: u32, value: u32) -> u32 {
    for_append_impl(input, length, value, for_compress_sorted)
}

pub fn for_select_bits(input: &[u8], base: u32, bits: u32, index: u32) -> u32 {
    assert!(bits <= 32);

    if bits == 32 {
        let offset = (index * 4) as usize;
        let val32 = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
        return base + val32;
    }

    let mut byte_offset = 0;
    let mut rem_index = index;

    if rem_index > 32 { let b = rem_index / 32; byte_offset += (b * 32 * bits) / 8; rem_index %= 32; }
    if rem_index > 16 { let b = rem_index / 16; byte_offset += (b * 16 * bits) / 8; rem_index %= 16; }
    if rem_index > 8  { let b = rem_index / 8;  byte_offset += (b * 8 * bits) / 8;  rem_index %= 8;  }

    let start_idx = rem_index * bits;
    byte_offset += start_idx / 8;
    let start_bit = start_idx % 8;

    let offset = byte_offset as usize;
    let val32 = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());

    if start_bit + bits < 32 {
        let mask = (1 << bits) - 1;
        return base + ((val32 >> start_bit) & mask);
    } else {
        let mask1 = (1 << bits) - 1;
        let mask2 = (1 << (bits - (32 - start_bit))) - 1;
        let v1 = (val32 >> start_bit) & mask1;
        let val32_next = u32::from_ne_bytes(input[offset+4..offset+8].try_into().unwrap());
        let v2 = val32_next & mask2;
        return base + ((v2 << (32 - start_bit)) | v1);
    }
}

pub fn for_select(input: &[u8], index: u32) -> u32 {
    let m = u32::from_ne_bytes(input[0..4].try_into().unwrap());
    let b = input[4] as u32;
    for_select_bits(&input[METADATA as usize..], m, b, index)
}

pub fn for_linear_search_bits(input: &[u8], length: u32, base: u32, bits: u32, value: u32) -> u32 {
    let mut i = 0;
    let mut found = -1;
    let mut offset = 0;

    if bits == 0 {
         return if value == base { 0 } else { length };
    }

    while i + 32 <= length {
        offset += FOR_LIN32[bits as usize](base, &input[offset as usize..], value, &mut found);
        if found >= 0 { return i + found as u32; }
        i += 32;
    }
    while i + 16 <= length {
        offset += FOR_LIN16[bits as usize](base, &input[offset as usize..], value, &mut found);
        if found >= 0 { return i + found as u32; }
        i += 16;
    }
    while i + 8 <= length {
        offset += FOR_LIN8[bits as usize](base, &input[offset as usize..], value, &mut found);
        if found >= 0 { return i + found as u32; }
        i += 8;
    }

    FOR_LINX[bits as usize](base, &input[offset as usize..], length - i, value, &mut found);
    if found >= 0 { return i + found as u32; }

    length
}

pub fn for_linear_search(input: &[u8], length: u32, value: u32) -> u32 {
    let m = u32::from_ne_bytes(input[0..4].try_into().unwrap());
    let b = input[4] as u32;
    for_linear_search_bits(&input[METADATA as usize..], length, m, b, value)
}

pub fn for_lower_bound_search_bits(input: &[u8], length: u32, base: u32, bits: u32, value: u32, actual: &mut u32) -> u32 {
    if length == 0 { return 0; }
    let mut imin = 0;
    let mut imax = length - 1;

    while imin + 1 < imax {
        let imid = imin + (imax - imin) / 2;
        let v = for_select_bits(input, base, bits, imid);
        if v >= value { imax = imid; } else { imin = imid; }
    }

    let v = for_select_bits(input, base, bits, imin);
    if v >= value { *actual = v; return imin; }

    let v = for_select_bits(input, base, bits, imax);
    *actual = v;
    imax
}

pub fn for_lower_bound_search(input: &[u8], length: u32, value: u32, actual: &mut u32) -> u32 {
    let m = u32::from_ne_bytes(input[0..4].try_into().unwrap());
    let b = input[4] as u32;
    for_lower_bound_search_bits(&input[METADATA as usize..], length, m, b, value, actual)
}
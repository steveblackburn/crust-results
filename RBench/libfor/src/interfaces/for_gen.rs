// This file was generated.
use std::convert::TryInto;

pub fn pack0_32(base: u32, input: &[u32], output: &mut [u8]) -> u32 { 0 }
pub fn pack0_16(base: u32, input: &[u32], output: &mut [u8]) -> u32 { 0 }
pub fn pack0_8(base: u32, input: &[u32], output: &mut [u8]) -> u32 { 0 }
pub fn unpack0_32(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  for k in 0..32 { output[k] = base; } 0
}
pub fn unpack0_16(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  for k in 0..16 { output[k] = base; } 0
}
pub fn unpack0_8(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  for k in 0..8 { output[k] = base; } 0
}
pub fn pack0_x(base: u32, input: &[u32], output: &mut [u8], length: u32) -> u32 { 0 }
pub fn unpack0_x(base: u32, input: &[u8], output: &mut [u32], length: u32) -> u32 {
  for k in 0..length as usize { output[k] = base; } 0
}
pub fn linsearch0_32(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  if base == value { *found = 0; } 0
}
pub fn linsearch0_16(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  if base == value { *found = 0; } 0
}
pub fn linsearch0_8(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  if base == value { *found = 0; } 0
}
pub fn linsearch0_x(base: u32, input: &[u8], length: u32, value: u32, found: &mut i32) -> u32 {
  if base == value && length > 0 { *found = 0; } 0
}
pub fn pack1_32(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 1;
  tmp |= (input[2] - base) << 2;
  tmp |= (input[3] - base) << 3;
  tmp |= (input[4] - base) << 4;
  tmp |= (input[5] - base) << 5;
  tmp |= (input[6] - base) << 6;
  tmp |= (input[7] - base) << 7;
  tmp |= (input[8] - base) << 8;
  tmp |= (input[9] - base) << 9;
  tmp |= (input[10] - base) << 10;
  tmp |= (input[11] - base) << 11;
  tmp |= (input[12] - base) << 12;
  tmp |= (input[13] - base) << 13;
  tmp |= (input[14] - base) << 14;
  tmp |= (input[15] - base) << 15;
  tmp |= (input[16] - base) << 16;
  tmp |= (input[17] - base) << 17;
  tmp |= (input[18] - base) << 18;
  tmp |= (input[19] - base) << 19;
  tmp |= (input[20] - base) << 20;
  tmp |= (input[21] - base) << 21;
  tmp |= (input[22] - base) << 22;
  tmp |= (input[23] - base) << 23;
  tmp |= (input[24] - base) << 24;
  tmp |= (input[25] - base) << 25;
  tmp |= (input[26] - base) << 26;
  tmp |= (input[27] - base) << 27;
  tmp |= (input[28] - base) << 28;
  tmp |= (input[29] - base) << 29;
  tmp |= (input[30] - base) << 30;
  tmp |= (input[31] - base) << 31;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack1_32(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 1);
  output[1] = base + ((in32_val >> 1) & 1);
  output[2] = base + ((in32_val >> 2) & 1);
  output[3] = base + ((in32_val >> 3) & 1);
  output[4] = base + ((in32_val >> 4) & 1);
  output[5] = base + ((in32_val >> 5) & 1);
  output[6] = base + ((in32_val >> 6) & 1);
  output[7] = base + ((in32_val >> 7) & 1);
  output[8] = base + ((in32_val >> 8) & 1);
  output[9] = base + ((in32_val >> 9) & 1);
  output[10] = base + ((in32_val >> 10) & 1);
  output[11] = base + ((in32_val >> 11) & 1);
  output[12] = base + ((in32_val >> 12) & 1);
  output[13] = base + ((in32_val >> 13) & 1);
  output[14] = base + ((in32_val >> 14) & 1);
  output[15] = base + ((in32_val >> 15) & 1);
  output[16] = base + ((in32_val >> 16) & 1);
  output[17] = base + ((in32_val >> 17) & 1);
  output[18] = base + ((in32_val >> 18) & 1);
  output[19] = base + ((in32_val >> 19) & 1);
  output[20] = base + ((in32_val >> 20) & 1);
  output[21] = base + ((in32_val >> 21) & 1);
  output[22] = base + ((in32_val >> 22) & 1);
  output[23] = base + ((in32_val >> 23) & 1);
  output[24] = base + ((in32_val >> 24) & 1);
  output[25] = base + ((in32_val >> 25) & 1);
  output[26] = base + ((in32_val >> 26) & 1);
  output[27] = base + ((in32_val >> 27) & 1);
  output[28] = base + ((in32_val >> 28) & 1);
  output[29] = base + ((in32_val >> 29) & 1);
  output[30] = base + ((in32_val >> 30) & 1);
  output[31] = base + ((in32_val >> 31) & 1);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack2_32(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 2;
  tmp |= (input[2] - base) << 4;
  tmp |= (input[3] - base) << 6;
  tmp |= (input[4] - base) << 8;
  tmp |= (input[5] - base) << 10;
  tmp |= (input[6] - base) << 12;
  tmp |= (input[7] - base) << 14;
  tmp |= (input[8] - base) << 16;
  tmp |= (input[9] - base) << 18;
  tmp |= (input[10] - base) << 20;
  tmp |= (input[11] - base) << 22;
  tmp |= (input[12] - base) << 24;
  tmp |= (input[13] - base) << 26;
  tmp |= (input[14] - base) << 28;
  tmp |= (input[15] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[16] - base) << 0;
  tmp |= (input[17] - base) << 2;
  tmp |= (input[18] - base) << 4;
  tmp |= (input[19] - base) << 6;
  tmp |= (input[20] - base) << 8;
  tmp |= (input[21] - base) << 10;
  tmp |= (input[22] - base) << 12;
  tmp |= (input[23] - base) << 14;
  tmp |= (input[24] - base) << 16;
  tmp |= (input[25] - base) << 18;
  tmp |= (input[26] - base) << 20;
  tmp |= (input[27] - base) << 22;
  tmp |= (input[28] - base) << 24;
  tmp |= (input[29] - base) << 26;
  tmp |= (input[30] - base) << 28;
  tmp |= (input[31] - base) << 30;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack2_32(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 3);
  output[1] = base + ((in32_val >> 2) & 3);
  output[2] = base + ((in32_val >> 4) & 3);
  output[3] = base + ((in32_val >> 6) & 3);
  output[4] = base + ((in32_val >> 8) & 3);
  output[5] = base + ((in32_val >> 10) & 3);
  output[6] = base + ((in32_val >> 12) & 3);
  output[7] = base + ((in32_val >> 14) & 3);
  output[8] = base + ((in32_val >> 16) & 3);
  output[9] = base + ((in32_val >> 18) & 3);
  output[10] = base + ((in32_val >> 20) & 3);
  output[11] = base + ((in32_val >> 22) & 3);
  output[12] = base + ((in32_val >> 24) & 3);
  output[13] = base + ((in32_val >> 26) & 3);
  output[14] = base + ((in32_val >> 28) & 3);
  output[15] = base + ((in32_val >> 30) & 3);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[16] = base + ((in32_val >> 0) & 3);
  output[17] = base + ((in32_val >> 2) & 3);
  output[18] = base + ((in32_val >> 4) & 3);
  output[19] = base + ((in32_val >> 6) & 3);
  output[20] = base + ((in32_val >> 8) & 3);
  output[21] = base + ((in32_val >> 10) & 3);
  output[22] = base + ((in32_val >> 12) & 3);
  output[23] = base + ((in32_val >> 14) & 3);
  output[24] = base + ((in32_val >> 16) & 3);
  output[25] = base + ((in32_val >> 18) & 3);
  output[26] = base + ((in32_val >> 20) & 3);
  output[27] = base + ((in32_val >> 22) & 3);
  output[28] = base + ((in32_val >> 24) & 3);
  output[29] = base + ((in32_val >> 26) & 3);
  output[30] = base + ((in32_val >> 28) & 3);
  output[31] = base + ((in32_val >> 30) & 3);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack3_32(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 3;
  tmp |= (input[2] - base) << 6;
  tmp |= (input[3] - base) << 9;
  tmp |= (input[4] - base) << 12;
  tmp |= (input[5] - base) << 15;
  tmp |= (input[6] - base) << 18;
  tmp |= (input[7] - base) << 21;
  tmp |= (input[8] - base) << 24;
  tmp |= (input[9] - base) << 27;
  tmp |= (input[10] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[10] - base) >> (3 - 1);
  tmp |= (input[11] - base) << 1;
  tmp |= (input[12] - base) << 4;
  tmp |= (input[13] - base) << 7;
  tmp |= (input[14] - base) << 10;
  tmp |= (input[15] - base) << 13;
  tmp |= (input[16] - base) << 16;
  tmp |= (input[17] - base) << 19;
  tmp |= (input[18] - base) << 22;
  tmp |= (input[19] - base) << 25;
  tmp |= (input[20] - base) << 28;
  tmp |= (input[21] - base) << 31;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[21] - base) >> (3 - 2);
  tmp |= (input[22] - base) << 2;
  tmp |= (input[23] - base) << 5;
  tmp |= (input[24] - base) << 8;
  tmp |= (input[25] - base) << 11;
  tmp |= (input[26] - base) << 14;
  tmp |= (input[27] - base) << 17;
  tmp |= (input[28] - base) << 20;
  tmp |= (input[29] - base) << 23;
  tmp |= (input[30] - base) << 26;
  tmp |= (input[31] - base) << 29;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack3_32(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 7);
  output[1] = base + ((in32_val >> 3) & 7);
  output[2] = base + ((in32_val >> 6) & 7);
  output[3] = base + ((in32_val >> 9) & 7);
  output[4] = base + ((in32_val >> 12) & 7);
  output[5] = base + ((in32_val >> 15) & 7);
  output[6] = base + ((in32_val >> 18) & 7);
  output[7] = base + ((in32_val >> 21) & 7);
  output[8] = base + ((in32_val >> 24) & 7);
  output[9] = base + ((in32_val >> 27) & 7);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1) << (3 - 1);
  output[10] = base + tmp;
  output[11] = base + ((in32_val >> 1) & 7);
  output[12] = base + ((in32_val >> 4) & 7);
  output[13] = base + ((in32_val >> 7) & 7);
  output[14] = base + ((in32_val >> 10) & 7);
  output[15] = base + ((in32_val >> 13) & 7);
  output[16] = base + ((in32_val >> 16) & 7);
  output[17] = base + ((in32_val >> 19) & 7);
  output[18] = base + ((in32_val >> 22) & 7);
  output[19] = base + ((in32_val >> 25) & 7);
  output[20] = base + ((in32_val >> 28) & 7);
  tmp = (in32_val >> 31);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (3 - 2);
  output[21] = base + tmp;
  output[22] = base + ((in32_val >> 2) & 7);
  output[23] = base + ((in32_val >> 5) & 7);
  output[24] = base + ((in32_val >> 8) & 7);
  output[25] = base + ((in32_val >> 11) & 7);
  output[26] = base + ((in32_val >> 14) & 7);
  output[27] = base + ((in32_val >> 17) & 7);
  output[28] = base + ((in32_val >> 20) & 7);
  output[29] = base + ((in32_val >> 23) & 7);
  output[30] = base + ((in32_val >> 26) & 7);
  output[31] = base + ((in32_val >> 29) & 7);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack4_32(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 4;
  tmp |= (input[2] - base) << 8;
  tmp |= (input[3] - base) << 12;
  tmp |= (input[4] - base) << 16;
  tmp |= (input[5] - base) << 20;
  tmp |= (input[6] - base) << 24;
  tmp |= (input[7] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) << 0;
  tmp |= (input[9] - base) << 4;
  tmp |= (input[10] - base) << 8;
  tmp |= (input[11] - base) << 12;
  tmp |= (input[12] - base) << 16;
  tmp |= (input[13] - base) << 20;
  tmp |= (input[14] - base) << 24;
  tmp |= (input[15] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[16] - base) << 0;
  tmp |= (input[17] - base) << 4;
  tmp |= (input[18] - base) << 8;
  tmp |= (input[19] - base) << 12;
  tmp |= (input[20] - base) << 16;
  tmp |= (input[21] - base) << 20;
  tmp |= (input[22] - base) << 24;
  tmp |= (input[23] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[24] - base) << 0;
  tmp |= (input[25] - base) << 4;
  tmp |= (input[26] - base) << 8;
  tmp |= (input[27] - base) << 12;
  tmp |= (input[28] - base) << 16;
  tmp |= (input[29] - base) << 20;
  tmp |= (input[30] - base) << 24;
  tmp |= (input[31] - base) << 28;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack4_32(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 15);
  output[1] = base + ((in32_val >> 4) & 15);
  output[2] = base + ((in32_val >> 8) & 15);
  output[3] = base + ((in32_val >> 12) & 15);
  output[4] = base + ((in32_val >> 16) & 15);
  output[5] = base + ((in32_val >> 20) & 15);
  output[6] = base + ((in32_val >> 24) & 15);
  output[7] = base + ((in32_val >> 28) & 15);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[8] = base + ((in32_val >> 0) & 15);
  output[9] = base + ((in32_val >> 4) & 15);
  output[10] = base + ((in32_val >> 8) & 15);
  output[11] = base + ((in32_val >> 12) & 15);
  output[12] = base + ((in32_val >> 16) & 15);
  output[13] = base + ((in32_val >> 20) & 15);
  output[14] = base + ((in32_val >> 24) & 15);
  output[15] = base + ((in32_val >> 28) & 15);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[16] = base + ((in32_val >> 0) & 15);
  output[17] = base + ((in32_val >> 4) & 15);
  output[18] = base + ((in32_val >> 8) & 15);
  output[19] = base + ((in32_val >> 12) & 15);
  output[20] = base + ((in32_val >> 16) & 15);
  output[21] = base + ((in32_val >> 20) & 15);
  output[22] = base + ((in32_val >> 24) & 15);
  output[23] = base + ((in32_val >> 28) & 15);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[24] = base + ((in32_val >> 0) & 15);
  output[25] = base + ((in32_val >> 4) & 15);
  output[26] = base + ((in32_val >> 8) & 15);
  output[27] = base + ((in32_val >> 12) & 15);
  output[28] = base + ((in32_val >> 16) & 15);
  output[29] = base + ((in32_val >> 20) & 15);
  output[30] = base + ((in32_val >> 24) & 15);
  output[31] = base + ((in32_val >> 28) & 15);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack5_32(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 5;
  tmp |= (input[2] - base) << 10;
  tmp |= (input[3] - base) << 15;
  tmp |= (input[4] - base) << 20;
  tmp |= (input[5] - base) << 25;
  tmp |= (input[6] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (5 - 3);
  tmp |= (input[7] - base) << 3;
  tmp |= (input[8] - base) << 8;
  tmp |= (input[9] - base) << 13;
  tmp |= (input[10] - base) << 18;
  tmp |= (input[11] - base) << 23;
  tmp |= (input[12] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) >> (5 - 1);
  tmp |= (input[13] - base) << 1;
  tmp |= (input[14] - base) << 6;
  tmp |= (input[15] - base) << 11;
  tmp |= (input[16] - base) << 16;
  tmp |= (input[17] - base) << 21;
  tmp |= (input[18] - base) << 26;
  tmp |= (input[19] - base) << 31;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[19] - base) >> (5 - 4);
  tmp |= (input[20] - base) << 4;
  tmp |= (input[21] - base) << 9;
  tmp |= (input[22] - base) << 14;
  tmp |= (input[23] - base) << 19;
  tmp |= (input[24] - base) << 24;
  tmp |= (input[25] - base) << 29;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[25] - base) >> (5 - 2);
  tmp |= (input[26] - base) << 2;
  tmp |= (input[27] - base) << 7;
  tmp |= (input[28] - base) << 12;
  tmp |= (input[29] - base) << 17;
  tmp |= (input[30] - base) << 22;
  tmp |= (input[31] - base) << 27;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack5_32(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 31);
  output[1] = base + ((in32_val >> 5) & 31);
  output[2] = base + ((in32_val >> 10) & 31);
  output[3] = base + ((in32_val >> 15) & 31);
  output[4] = base + ((in32_val >> 20) & 31);
  output[5] = base + ((in32_val >> 25) & 31);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 7) << (5 - 3);
  output[6] = base + tmp;
  output[7] = base + ((in32_val >> 3) & 31);
  output[8] = base + ((in32_val >> 8) & 31);
  output[9] = base + ((in32_val >> 13) & 31);
  output[10] = base + ((in32_val >> 18) & 31);
  output[11] = base + ((in32_val >> 23) & 31);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1) << (5 - 1);
  output[12] = base + tmp;
  output[13] = base + ((in32_val >> 1) & 31);
  output[14] = base + ((in32_val >> 6) & 31);
  output[15] = base + ((in32_val >> 11) & 31);
  output[16] = base + ((in32_val >> 16) & 31);
  output[17] = base + ((in32_val >> 21) & 31);
  output[18] = base + ((in32_val >> 26) & 31);
  tmp = (in32_val >> 31);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (5 - 4);
  output[19] = base + tmp;
  output[20] = base + ((in32_val >> 4) & 31);
  output[21] = base + ((in32_val >> 9) & 31);
  output[22] = base + ((in32_val >> 14) & 31);
  output[23] = base + ((in32_val >> 19) & 31);
  output[24] = base + ((in32_val >> 24) & 31);
  tmp = (in32_val >> 29);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (5 - 2);
  output[25] = base + tmp;
  output[26] = base + ((in32_val >> 2) & 31);
  output[27] = base + ((in32_val >> 7) & 31);
  output[28] = base + ((in32_val >> 12) & 31);
  output[29] = base + ((in32_val >> 17) & 31);
  output[30] = base + ((in32_val >> 22) & 31);
  output[31] = base + ((in32_val >> 27) & 31);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack6_32(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 6;
  tmp |= (input[2] - base) << 12;
  tmp |= (input[3] - base) << 18;
  tmp |= (input[4] - base) << 24;
  tmp |= (input[5] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (6 - 4);
  tmp |= (input[6] - base) << 4;
  tmp |= (input[7] - base) << 10;
  tmp |= (input[8] - base) << 16;
  tmp |= (input[9] - base) << 22;
  tmp |= (input[10] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[10] - base) >> (6 - 2);
  tmp |= (input[11] - base) << 2;
  tmp |= (input[12] - base) << 8;
  tmp |= (input[13] - base) << 14;
  tmp |= (input[14] - base) << 20;
  tmp |= (input[15] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[16] - base) << 0;
  tmp |= (input[17] - base) << 6;
  tmp |= (input[18] - base) << 12;
  tmp |= (input[19] - base) << 18;
  tmp |= (input[20] - base) << 24;
  tmp |= (input[21] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[21] - base) >> (6 - 4);
  tmp |= (input[22] - base) << 4;
  tmp |= (input[23] - base) << 10;
  tmp |= (input[24] - base) << 16;
  tmp |= (input[25] - base) << 22;
  tmp |= (input[26] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[26] - base) >> (6 - 2);
  tmp |= (input[27] - base) << 2;
  tmp |= (input[28] - base) << 8;
  tmp |= (input[29] - base) << 14;
  tmp |= (input[30] - base) << 20;
  tmp |= (input[31] - base) << 26;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack6_32(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 63);
  output[1] = base + ((in32_val >> 6) & 63);
  output[2] = base + ((in32_val >> 12) & 63);
  output[3] = base + ((in32_val >> 18) & 63);
  output[4] = base + ((in32_val >> 24) & 63);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (6 - 4);
  output[5] = base + tmp;
  output[6] = base + ((in32_val >> 4) & 63);
  output[7] = base + ((in32_val >> 10) & 63);
  output[8] = base + ((in32_val >> 16) & 63);
  output[9] = base + ((in32_val >> 22) & 63);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (6 - 2);
  output[10] = base + tmp;
  output[11] = base + ((in32_val >> 2) & 63);
  output[12] = base + ((in32_val >> 8) & 63);
  output[13] = base + ((in32_val >> 14) & 63);
  output[14] = base + ((in32_val >> 20) & 63);
  output[15] = base + ((in32_val >> 26) & 63);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[16] = base + ((in32_val >> 0) & 63);
  output[17] = base + ((in32_val >> 6) & 63);
  output[18] = base + ((in32_val >> 12) & 63);
  output[19] = base + ((in32_val >> 18) & 63);
  output[20] = base + ((in32_val >> 24) & 63);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (6 - 4);
  output[21] = base + tmp;
  output[22] = base + ((in32_val >> 4) & 63);
  output[23] = base + ((in32_val >> 10) & 63);
  output[24] = base + ((in32_val >> 16) & 63);
  output[25] = base + ((in32_val >> 22) & 63);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (6 - 2);
  output[26] = base + tmp;
  output[27] = base + ((in32_val >> 2) & 63);
  output[28] = base + ((in32_val >> 8) & 63);
  output[29] = base + ((in32_val >> 14) & 63);
  output[30] = base + ((in32_val >> 20) & 63);
  output[31] = base + ((in32_val >> 26) & 63);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack7_32(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 7;
  tmp |= (input[2] - base) << 14;
  tmp |= (input[3] - base) << 21;
  tmp |= (input[4] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (7 - 3);
  tmp |= (input[5] - base) << 3;
  tmp |= (input[6] - base) << 10;
  tmp |= (input[7] - base) << 17;
  tmp |= (input[8] - base) << 24;
  tmp |= (input[9] - base) << 31;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[9] - base) >> (7 - 6);
  tmp |= (input[10] - base) << 6;
  tmp |= (input[11] - base) << 13;
  tmp |= (input[12] - base) << 20;
  tmp |= (input[13] - base) << 27;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[13] - base) >> (7 - 2);
  tmp |= (input[14] - base) << 2;
  tmp |= (input[15] - base) << 9;
  tmp |= (input[16] - base) << 16;
  tmp |= (input[17] - base) << 23;
  tmp |= (input[18] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[18] - base) >> (7 - 5);
  tmp |= (input[19] - base) << 5;
  tmp |= (input[20] - base) << 12;
  tmp |= (input[21] - base) << 19;
  tmp |= (input[22] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[22] - base) >> (7 - 1);
  tmp |= (input[23] - base) << 1;
  tmp |= (input[24] - base) << 8;
  tmp |= (input[25] - base) << 15;
  tmp |= (input[26] - base) << 22;
  tmp |= (input[27] - base) << 29;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[27] - base) >> (7 - 4);
  tmp |= (input[28] - base) << 4;
  tmp |= (input[29] - base) << 11;
  tmp |= (input[30] - base) << 18;
  tmp |= (input[31] - base) << 25;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack7_32(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 127);
  output[1] = base + ((in32_val >> 7) & 127);
  output[2] = base + ((in32_val >> 14) & 127);
  output[3] = base + ((in32_val >> 21) & 127);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 7) << (7 - 3);
  output[4] = base + tmp;
  output[5] = base + ((in32_val >> 3) & 127);
  output[6] = base + ((in32_val >> 10) & 127);
  output[7] = base + ((in32_val >> 17) & 127);
  output[8] = base + ((in32_val >> 24) & 127);
  tmp = (in32_val >> 31);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (7 - 6);
  output[9] = base + tmp;
  output[10] = base + ((in32_val >> 6) & 127);
  output[11] = base + ((in32_val >> 13) & 127);
  output[12] = base + ((in32_val >> 20) & 127);
  tmp = (in32_val >> 27);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (7 - 2);
  output[13] = base + tmp;
  output[14] = base + ((in32_val >> 2) & 127);
  output[15] = base + ((in32_val >> 9) & 127);
  output[16] = base + ((in32_val >> 16) & 127);
  output[17] = base + ((in32_val >> 23) & 127);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 31) << (7 - 5);
  output[18] = base + tmp;
  output[19] = base + ((in32_val >> 5) & 127);
  output[20] = base + ((in32_val >> 12) & 127);
  output[21] = base + ((in32_val >> 19) & 127);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1) << (7 - 1);
  output[22] = base + tmp;
  output[23] = base + ((in32_val >> 1) & 127);
  output[24] = base + ((in32_val >> 8) & 127);
  output[25] = base + ((in32_val >> 15) & 127);
  output[26] = base + ((in32_val >> 22) & 127);
  tmp = (in32_val >> 29);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (7 - 4);
  output[27] = base + tmp;
  output[28] = base + ((in32_val >> 4) & 127);
  output[29] = base + ((in32_val >> 11) & 127);
  output[30] = base + ((in32_val >> 18) & 127);
  output[31] = base + ((in32_val >> 25) & 127);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack8_32(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 8;
  tmp |= (input[2] - base) << 16;
  tmp |= (input[3] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) << 0;
  tmp |= (input[5] - base) << 8;
  tmp |= (input[6] - base) << 16;
  tmp |= (input[7] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) << 0;
  tmp |= (input[9] - base) << 8;
  tmp |= (input[10] - base) << 16;
  tmp |= (input[11] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) << 0;
  tmp |= (input[13] - base) << 8;
  tmp |= (input[14] - base) << 16;
  tmp |= (input[15] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[16] - base) << 0;
  tmp |= (input[17] - base) << 8;
  tmp |= (input[18] - base) << 16;
  tmp |= (input[19] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[20] - base) << 0;
  tmp |= (input[21] - base) << 8;
  tmp |= (input[22] - base) << 16;
  tmp |= (input[23] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[24] - base) << 0;
  tmp |= (input[25] - base) << 8;
  tmp |= (input[26] - base) << 16;
  tmp |= (input[27] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[28] - base) << 0;
  tmp |= (input[29] - base) << 8;
  tmp |= (input[30] - base) << 16;
  tmp |= (input[31] - base) << 24;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack8_32(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 255);
  output[1] = base + ((in32_val >> 8) & 255);
  output[2] = base + ((in32_val >> 16) & 255);
  output[3] = base + ((in32_val >> 24) & 255);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[4] = base + ((in32_val >> 0) & 255);
  output[5] = base + ((in32_val >> 8) & 255);
  output[6] = base + ((in32_val >> 16) & 255);
  output[7] = base + ((in32_val >> 24) & 255);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[8] = base + ((in32_val >> 0) & 255);
  output[9] = base + ((in32_val >> 8) & 255);
  output[10] = base + ((in32_val >> 16) & 255);
  output[11] = base + ((in32_val >> 24) & 255);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[12] = base + ((in32_val >> 0) & 255);
  output[13] = base + ((in32_val >> 8) & 255);
  output[14] = base + ((in32_val >> 16) & 255);
  output[15] = base + ((in32_val >> 24) & 255);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[16] = base + ((in32_val >> 0) & 255);
  output[17] = base + ((in32_val >> 8) & 255);
  output[18] = base + ((in32_val >> 16) & 255);
  output[19] = base + ((in32_val >> 24) & 255);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[20] = base + ((in32_val >> 0) & 255);
  output[21] = base + ((in32_val >> 8) & 255);
  output[22] = base + ((in32_val >> 16) & 255);
  output[23] = base + ((in32_val >> 24) & 255);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[24] = base + ((in32_val >> 0) & 255);
  output[25] = base + ((in32_val >> 8) & 255);
  output[26] = base + ((in32_val >> 16) & 255);
  output[27] = base + ((in32_val >> 24) & 255);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[28] = base + ((in32_val >> 0) & 255);
  output[29] = base + ((in32_val >> 8) & 255);
  output[30] = base + ((in32_val >> 16) & 255);
  output[31] = base + ((in32_val >> 24) & 255);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack9_32(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 9;
  tmp |= (input[2] - base) << 18;
  tmp |= (input[3] - base) << 27;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (9 - 4);
  tmp |= (input[4] - base) << 4;
  tmp |= (input[5] - base) << 13;
  tmp |= (input[6] - base) << 22;
  tmp |= (input[7] - base) << 31;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (9 - 8);
  tmp |= (input[8] - base) << 8;
  tmp |= (input[9] - base) << 17;
  tmp |= (input[10] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[10] - base) >> (9 - 3);
  tmp |= (input[11] - base) << 3;
  tmp |= (input[12] - base) << 12;
  tmp |= (input[13] - base) << 21;
  tmp |= (input[14] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[14] - base) >> (9 - 7);
  tmp |= (input[15] - base) << 7;
  tmp |= (input[16] - base) << 16;
  tmp |= (input[17] - base) << 25;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[17] - base) >> (9 - 2);
  tmp |= (input[18] - base) << 2;
  tmp |= (input[19] - base) << 11;
  tmp |= (input[20] - base) << 20;
  tmp |= (input[21] - base) << 29;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[21] - base) >> (9 - 6);
  tmp |= (input[22] - base) << 6;
  tmp |= (input[23] - base) << 15;
  tmp |= (input[24] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[24] - base) >> (9 - 1);
  tmp |= (input[25] - base) << 1;
  tmp |= (input[26] - base) << 10;
  tmp |= (input[27] - base) << 19;
  tmp |= (input[28] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[28] - base) >> (9 - 5);
  tmp |= (input[29] - base) << 5;
  tmp |= (input[30] - base) << 14;
  tmp |= (input[31] - base) << 23;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack9_32(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 511);
  output[1] = base + ((in32_val >> 9) & 511);
  output[2] = base + ((in32_val >> 18) & 511);
  tmp = (in32_val >> 27);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (9 - 4);
  output[3] = base + tmp;
  output[4] = base + ((in32_val >> 4) & 511);
  output[5] = base + ((in32_val >> 13) & 511);
  output[6] = base + ((in32_val >> 22) & 511);
  tmp = (in32_val >> 31);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (9 - 8);
  output[7] = base + tmp;
  output[8] = base + ((in32_val >> 8) & 511);
  output[9] = base + ((in32_val >> 17) & 511);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 7) << (9 - 3);
  output[10] = base + tmp;
  output[11] = base + ((in32_val >> 3) & 511);
  output[12] = base + ((in32_val >> 12) & 511);
  output[13] = base + ((in32_val >> 21) & 511);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 127) << (9 - 7);
  output[14] = base + tmp;
  output[15] = base + ((in32_val >> 7) & 511);
  output[16] = base + ((in32_val >> 16) & 511);
  tmp = (in32_val >> 25);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (9 - 2);
  output[17] = base + tmp;
  output[18] = base + ((in32_val >> 2) & 511);
  output[19] = base + ((in32_val >> 11) & 511);
  output[20] = base + ((in32_val >> 20) & 511);
  tmp = (in32_val >> 29);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (9 - 6);
  output[21] = base + tmp;
  output[22] = base + ((in32_val >> 6) & 511);
  output[23] = base + ((in32_val >> 15) & 511);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1) << (9 - 1);
  output[24] = base + tmp;
  output[25] = base + ((in32_val >> 1) & 511);
  output[26] = base + ((in32_val >> 10) & 511);
  output[27] = base + ((in32_val >> 19) & 511);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 31) << (9 - 5);
  output[28] = base + tmp;
  output[29] = base + ((in32_val >> 5) & 511);
  output[30] = base + ((in32_val >> 14) & 511);
  output[31] = base + ((in32_val >> 23) & 511);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack10_32(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 10;
  tmp |= (input[2] - base) << 20;
  tmp |= (input[3] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (10 - 8);
  tmp |= (input[4] - base) << 8;
  tmp |= (input[5] - base) << 18;
  tmp |= (input[6] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (10 - 6);
  tmp |= (input[7] - base) << 6;
  tmp |= (input[8] - base) << 16;
  tmp |= (input[9] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[9] - base) >> (10 - 4);
  tmp |= (input[10] - base) << 4;
  tmp |= (input[11] - base) << 14;
  tmp |= (input[12] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) >> (10 - 2);
  tmp |= (input[13] - base) << 2;
  tmp |= (input[14] - base) << 12;
  tmp |= (input[15] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[16] - base) << 0;
  tmp |= (input[17] - base) << 10;
  tmp |= (input[18] - base) << 20;
  tmp |= (input[19] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[19] - base) >> (10 - 8);
  tmp |= (input[20] - base) << 8;
  tmp |= (input[21] - base) << 18;
  tmp |= (input[22] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[22] - base) >> (10 - 6);
  tmp |= (input[23] - base) << 6;
  tmp |= (input[24] - base) << 16;
  tmp |= (input[25] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[25] - base) >> (10 - 4);
  tmp |= (input[26] - base) << 4;
  tmp |= (input[27] - base) << 14;
  tmp |= (input[28] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[28] - base) >> (10 - 2);
  tmp |= (input[29] - base) << 2;
  tmp |= (input[30] - base) << 12;
  tmp |= (input[31] - base) << 22;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack10_32(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 1023);
  output[1] = base + ((in32_val >> 10) & 1023);
  output[2] = base + ((in32_val >> 20) & 1023);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (10 - 8);
  output[3] = base + tmp;
  output[4] = base + ((in32_val >> 8) & 1023);
  output[5] = base + ((in32_val >> 18) & 1023);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (10 - 6);
  output[6] = base + tmp;
  output[7] = base + ((in32_val >> 6) & 1023);
  output[8] = base + ((in32_val >> 16) & 1023);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (10 - 4);
  output[9] = base + tmp;
  output[10] = base + ((in32_val >> 4) & 1023);
  output[11] = base + ((in32_val >> 14) & 1023);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (10 - 2);
  output[12] = base + tmp;
  output[13] = base + ((in32_val >> 2) & 1023);
  output[14] = base + ((in32_val >> 12) & 1023);
  output[15] = base + ((in32_val >> 22) & 1023);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[16] = base + ((in32_val >> 0) & 1023);
  output[17] = base + ((in32_val >> 10) & 1023);
  output[18] = base + ((in32_val >> 20) & 1023);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (10 - 8);
  output[19] = base + tmp;
  output[20] = base + ((in32_val >> 8) & 1023);
  output[21] = base + ((in32_val >> 18) & 1023);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (10 - 6);
  output[22] = base + tmp;
  output[23] = base + ((in32_val >> 6) & 1023);
  output[24] = base + ((in32_val >> 16) & 1023);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (10 - 4);
  output[25] = base + tmp;
  output[26] = base + ((in32_val >> 4) & 1023);
  output[27] = base + ((in32_val >> 14) & 1023);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (10 - 2);
  output[28] = base + tmp;
  output[29] = base + ((in32_val >> 2) & 1023);
  output[30] = base + ((in32_val >> 12) & 1023);
  output[31] = base + ((in32_val >> 22) & 1023);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack11_32(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 11;
  tmp |= (input[2] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (11 - 1);
  tmp |= (input[3] - base) << 1;
  tmp |= (input[4] - base) << 12;
  tmp |= (input[5] - base) << 23;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (11 - 2);
  tmp |= (input[6] - base) << 2;
  tmp |= (input[7] - base) << 13;
  tmp |= (input[8] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) >> (11 - 3);
  tmp |= (input[9] - base) << 3;
  tmp |= (input[10] - base) << 14;
  tmp |= (input[11] - base) << 25;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[11] - base) >> (11 - 4);
  tmp |= (input[12] - base) << 4;
  tmp |= (input[13] - base) << 15;
  tmp |= (input[14] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[14] - base) >> (11 - 5);
  tmp |= (input[15] - base) << 5;
  tmp |= (input[16] - base) << 16;
  tmp |= (input[17] - base) << 27;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[17] - base) >> (11 - 6);
  tmp |= (input[18] - base) << 6;
  tmp |= (input[19] - base) << 17;
  tmp |= (input[20] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[20] - base) >> (11 - 7);
  tmp |= (input[21] - base) << 7;
  tmp |= (input[22] - base) << 18;
  tmp |= (input[23] - base) << 29;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[23] - base) >> (11 - 8);
  tmp |= (input[24] - base) << 8;
  tmp |= (input[25] - base) << 19;
  tmp |= (input[26] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[26] - base) >> (11 - 9);
  tmp |= (input[27] - base) << 9;
  tmp |= (input[28] - base) << 20;
  tmp |= (input[29] - base) << 31;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[29] - base) >> (11 - 10);
  tmp |= (input[30] - base) << 10;
  tmp |= (input[31] - base) << 21;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack11_32(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 2047);
  output[1] = base + ((in32_val >> 11) & 2047);
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1) << (11 - 1);
  output[2] = base + tmp;
  output[3] = base + ((in32_val >> 1) & 2047);
  output[4] = base + ((in32_val >> 12) & 2047);
  tmp = (in32_val >> 23);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (11 - 2);
  output[5] = base + tmp;
  output[6] = base + ((in32_val >> 2) & 2047);
  output[7] = base + ((in32_val >> 13) & 2047);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 7) << (11 - 3);
  output[8] = base + tmp;
  output[9] = base + ((in32_val >> 3) & 2047);
  output[10] = base + ((in32_val >> 14) & 2047);
  tmp = (in32_val >> 25);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (11 - 4);
  output[11] = base + tmp;
  output[12] = base + ((in32_val >> 4) & 2047);
  output[13] = base + ((in32_val >> 15) & 2047);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 31) << (11 - 5);
  output[14] = base + tmp;
  output[15] = base + ((in32_val >> 5) & 2047);
  output[16] = base + ((in32_val >> 16) & 2047);
  tmp = (in32_val >> 27);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (11 - 6);
  output[17] = base + tmp;
  output[18] = base + ((in32_val >> 6) & 2047);
  output[19] = base + ((in32_val >> 17) & 2047);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 127) << (11 - 7);
  output[20] = base + tmp;
  output[21] = base + ((in32_val >> 7) & 2047);
  output[22] = base + ((in32_val >> 18) & 2047);
  tmp = (in32_val >> 29);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (11 - 8);
  output[23] = base + tmp;
  output[24] = base + ((in32_val >> 8) & 2047);
  output[25] = base + ((in32_val >> 19) & 2047);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 511) << (11 - 9);
  output[26] = base + tmp;
  output[27] = base + ((in32_val >> 9) & 2047);
  output[28] = base + ((in32_val >> 20) & 2047);
  tmp = (in32_val >> 31);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1023) << (11 - 10);
  output[29] = base + tmp;
  output[30] = base + ((in32_val >> 10) & 2047);
  output[31] = base + ((in32_val >> 21) & 2047);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack12_32(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 12;
  tmp |= (input[2] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (12 - 4);
  tmp |= (input[3] - base) << 4;
  tmp |= (input[4] - base) << 16;
  tmp |= (input[5] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (12 - 8);
  tmp |= (input[6] - base) << 8;
  tmp |= (input[7] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) << 0;
  tmp |= (input[9] - base) << 12;
  tmp |= (input[10] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[10] - base) >> (12 - 4);
  tmp |= (input[11] - base) << 4;
  tmp |= (input[12] - base) << 16;
  tmp |= (input[13] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[13] - base) >> (12 - 8);
  tmp |= (input[14] - base) << 8;
  tmp |= (input[15] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[16] - base) << 0;
  tmp |= (input[17] - base) << 12;
  tmp |= (input[18] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[18] - base) >> (12 - 4);
  tmp |= (input[19] - base) << 4;
  tmp |= (input[20] - base) << 16;
  tmp |= (input[21] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[21] - base) >> (12 - 8);
  tmp |= (input[22] - base) << 8;
  tmp |= (input[23] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[24] - base) << 0;
  tmp |= (input[25] - base) << 12;
  tmp |= (input[26] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[26] - base) >> (12 - 4);
  tmp |= (input[27] - base) << 4;
  tmp |= (input[28] - base) << 16;
  tmp |= (input[29] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[29] - base) >> (12 - 8);
  tmp |= (input[30] - base) << 8;
  tmp |= (input[31] - base) << 20;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack12_32(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 4095);
  output[1] = base + ((in32_val >> 12) & 4095);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (12 - 4);
  output[2] = base + tmp;
  output[3] = base + ((in32_val >> 4) & 4095);
  output[4] = base + ((in32_val >> 16) & 4095);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (12 - 8);
  output[5] = base + tmp;
  output[6] = base + ((in32_val >> 8) & 4095);
  output[7] = base + ((in32_val >> 20) & 4095);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[8] = base + ((in32_val >> 0) & 4095);
  output[9] = base + ((in32_val >> 12) & 4095);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (12 - 4);
  output[10] = base + tmp;
  output[11] = base + ((in32_val >> 4) & 4095);
  output[12] = base + ((in32_val >> 16) & 4095);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (12 - 8);
  output[13] = base + tmp;
  output[14] = base + ((in32_val >> 8) & 4095);
  output[15] = base + ((in32_val >> 20) & 4095);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[16] = base + ((in32_val >> 0) & 4095);
  output[17] = base + ((in32_val >> 12) & 4095);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (12 - 4);
  output[18] = base + tmp;
  output[19] = base + ((in32_val >> 4) & 4095);
  output[20] = base + ((in32_val >> 16) & 4095);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (12 - 8);
  output[21] = base + tmp;
  output[22] = base + ((in32_val >> 8) & 4095);
  output[23] = base + ((in32_val >> 20) & 4095);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[24] = base + ((in32_val >> 0) & 4095);
  output[25] = base + ((in32_val >> 12) & 4095);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (12 - 4);
  output[26] = base + tmp;
  output[27] = base + ((in32_val >> 4) & 4095);
  output[28] = base + ((in32_val >> 16) & 4095);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (12 - 8);
  output[29] = base + tmp;
  output[30] = base + ((in32_val >> 8) & 4095);
  output[31] = base + ((in32_val >> 20) & 4095);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack13_32(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 13;
  tmp |= (input[2] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (13 - 7);
  tmp |= (input[3] - base) << 7;
  tmp |= (input[4] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (13 - 1);
  tmp |= (input[5] - base) << 1;
  tmp |= (input[6] - base) << 14;
  tmp |= (input[7] - base) << 27;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (13 - 8);
  tmp |= (input[8] - base) << 8;
  tmp |= (input[9] - base) << 21;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[9] - base) >> (13 - 2);
  tmp |= (input[10] - base) << 2;
  tmp |= (input[11] - base) << 15;
  tmp |= (input[12] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) >> (13 - 9);
  tmp |= (input[13] - base) << 9;
  tmp |= (input[14] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[14] - base) >> (13 - 3);
  tmp |= (input[15] - base) << 3;
  tmp |= (input[16] - base) << 16;
  tmp |= (input[17] - base) << 29;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[17] - base) >> (13 - 10);
  tmp |= (input[18] - base) << 10;
  tmp |= (input[19] - base) << 23;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[19] - base) >> (13 - 4);
  tmp |= (input[20] - base) << 4;
  tmp |= (input[21] - base) << 17;
  tmp |= (input[22] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[22] - base) >> (13 - 11);
  tmp |= (input[23] - base) << 11;
  tmp |= (input[24] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[24] - base) >> (13 - 5);
  tmp |= (input[25] - base) << 5;
  tmp |= (input[26] - base) << 18;
  tmp |= (input[27] - base) << 31;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[27] - base) >> (13 - 12);
  tmp |= (input[28] - base) << 12;
  tmp |= (input[29] - base) << 25;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[29] - base) >> (13 - 6);
  tmp |= (input[30] - base) << 6;
  tmp |= (input[31] - base) << 19;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack13_32(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 8191);
  output[1] = base + ((in32_val >> 13) & 8191);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 127) << (13 - 7);
  output[2] = base + tmp;
  output[3] = base + ((in32_val >> 7) & 8191);
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1) << (13 - 1);
  output[4] = base + tmp;
  output[5] = base + ((in32_val >> 1) & 8191);
  output[6] = base + ((in32_val >> 14) & 8191);
  tmp = (in32_val >> 27);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (13 - 8);
  output[7] = base + tmp;
  output[8] = base + ((in32_val >> 8) & 8191);
  tmp = (in32_val >> 21);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (13 - 2);
  output[9] = base + tmp;
  output[10] = base + ((in32_val >> 2) & 8191);
  output[11] = base + ((in32_val >> 15) & 8191);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 511) << (13 - 9);
  output[12] = base + tmp;
  output[13] = base + ((in32_val >> 9) & 8191);
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 7) << (13 - 3);
  output[14] = base + tmp;
  output[15] = base + ((in32_val >> 3) & 8191);
  output[16] = base + ((in32_val >> 16) & 8191);
  tmp = (in32_val >> 29);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1023) << (13 - 10);
  output[17] = base + tmp;
  output[18] = base + ((in32_val >> 10) & 8191);
  tmp = (in32_val >> 23);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (13 - 4);
  output[19] = base + tmp;
  output[20] = base + ((in32_val >> 4) & 8191);
  output[21] = base + ((in32_val >> 17) & 8191);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 2047) << (13 - 11);
  output[22] = base + tmp;
  output[23] = base + ((in32_val >> 11) & 8191);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 31) << (13 - 5);
  output[24] = base + tmp;
  output[25] = base + ((in32_val >> 5) & 8191);
  output[26] = base + ((in32_val >> 18) & 8191);
  tmp = (in32_val >> 31);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (13 - 12);
  output[27] = base + tmp;
  output[28] = base + ((in32_val >> 12) & 8191);
  tmp = (in32_val >> 25);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (13 - 6);
  output[29] = base + tmp;
  output[30] = base + ((in32_val >> 6) & 8191);
  output[31] = base + ((in32_val >> 19) & 8191);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack14_32(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 14;
  tmp |= (input[2] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (14 - 10);
  tmp |= (input[3] - base) << 10;
  tmp |= (input[4] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (14 - 6);
  tmp |= (input[5] - base) << 6;
  tmp |= (input[6] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (14 - 2);
  tmp |= (input[7] - base) << 2;
  tmp |= (input[8] - base) << 16;
  tmp |= (input[9] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[9] - base) >> (14 - 12);
  tmp |= (input[10] - base) << 12;
  tmp |= (input[11] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[11] - base) >> (14 - 8);
  tmp |= (input[12] - base) << 8;
  tmp |= (input[13] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[13] - base) >> (14 - 4);
  tmp |= (input[14] - base) << 4;
  tmp |= (input[15] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[16] - base) << 0;
  tmp |= (input[17] - base) << 14;
  tmp |= (input[18] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[18] - base) >> (14 - 10);
  tmp |= (input[19] - base) << 10;
  tmp |= (input[20] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[20] - base) >> (14 - 6);
  tmp |= (input[21] - base) << 6;
  tmp |= (input[22] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[22] - base) >> (14 - 2);
  tmp |= (input[23] - base) << 2;
  tmp |= (input[24] - base) << 16;
  tmp |= (input[25] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[25] - base) >> (14 - 12);
  tmp |= (input[26] - base) << 12;
  tmp |= (input[27] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[27] - base) >> (14 - 8);
  tmp |= (input[28] - base) << 8;
  tmp |= (input[29] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[29] - base) >> (14 - 4);
  tmp |= (input[30] - base) << 4;
  tmp |= (input[31] - base) << 18;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack14_32(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 16383);
  output[1] = base + ((in32_val >> 14) & 16383);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1023) << (14 - 10);
  output[2] = base + tmp;
  output[3] = base + ((in32_val >> 10) & 16383);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (14 - 6);
  output[4] = base + tmp;
  output[5] = base + ((in32_val >> 6) & 16383);
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (14 - 2);
  output[6] = base + tmp;
  output[7] = base + ((in32_val >> 2) & 16383);
  output[8] = base + ((in32_val >> 16) & 16383);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (14 - 12);
  output[9] = base + tmp;
  output[10] = base + ((in32_val >> 12) & 16383);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (14 - 8);
  output[11] = base + tmp;
  output[12] = base + ((in32_val >> 8) & 16383);
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (14 - 4);
  output[13] = base + tmp;
  output[14] = base + ((in32_val >> 4) & 16383);
  output[15] = base + ((in32_val >> 18) & 16383);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[16] = base + ((in32_val >> 0) & 16383);
  output[17] = base + ((in32_val >> 14) & 16383);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1023) << (14 - 10);
  output[18] = base + tmp;
  output[19] = base + ((in32_val >> 10) & 16383);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (14 - 6);
  output[20] = base + tmp;
  output[21] = base + ((in32_val >> 6) & 16383);
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (14 - 2);
  output[22] = base + tmp;
  output[23] = base + ((in32_val >> 2) & 16383);
  output[24] = base + ((in32_val >> 16) & 16383);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (14 - 12);
  output[25] = base + tmp;
  output[26] = base + ((in32_val >> 12) & 16383);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (14 - 8);
  output[27] = base + tmp;
  output[28] = base + ((in32_val >> 8) & 16383);
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (14 - 4);
  output[29] = base + tmp;
  output[30] = base + ((in32_val >> 4) & 16383);
  output[31] = base + ((in32_val >> 18) & 16383);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack15_32(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 15;
  tmp |= (input[2] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (15 - 13);
  tmp |= (input[3] - base) << 13;
  tmp |= (input[4] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (15 - 11);
  tmp |= (input[5] - base) << 11;
  tmp |= (input[6] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (15 - 9);
  tmp |= (input[7] - base) << 9;
  tmp |= (input[8] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) >> (15 - 7);
  tmp |= (input[9] - base) << 7;
  tmp |= (input[10] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[10] - base) >> (15 - 5);
  tmp |= (input[11] - base) << 5;
  tmp |= (input[12] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) >> (15 - 3);
  tmp |= (input[13] - base) << 3;
  tmp |= (input[14] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[14] - base) >> (15 - 1);
  tmp |= (input[15] - base) << 1;
  tmp |= (input[16] - base) << 16;
  tmp |= (input[17] - base) << 31;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[17] - base) >> (15 - 14);
  tmp |= (input[18] - base) << 14;
  tmp |= (input[19] - base) << 29;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[19] - base) >> (15 - 12);
  tmp |= (input[20] - base) << 12;
  tmp |= (input[21] - base) << 27;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[21] - base) >> (15 - 10);
  tmp |= (input[22] - base) << 10;
  tmp |= (input[23] - base) << 25;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[23] - base) >> (15 - 8);
  tmp |= (input[24] - base) << 8;
  tmp |= (input[25] - base) << 23;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[25] - base) >> (15 - 6);
  tmp |= (input[26] - base) << 6;
  tmp |= (input[27] - base) << 21;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[27] - base) >> (15 - 4);
  tmp |= (input[28] - base) << 4;
  tmp |= (input[29] - base) << 19;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[29] - base) >> (15 - 2);
  tmp |= (input[30] - base) << 2;
  tmp |= (input[31] - base) << 17;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack15_32(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 32767);
  output[1] = base + ((in32_val >> 15) & 32767);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 8191) << (15 - 13);
  output[2] = base + tmp;
  output[3] = base + ((in32_val >> 13) & 32767);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 2047) << (15 - 11);
  output[4] = base + tmp;
  output[5] = base + ((in32_val >> 11) & 32767);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 511) << (15 - 9);
  output[6] = base + tmp;
  output[7] = base + ((in32_val >> 9) & 32767);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 127) << (15 - 7);
  output[8] = base + tmp;
  output[9] = base + ((in32_val >> 7) & 32767);
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 31) << (15 - 5);
  output[10] = base + tmp;
  output[11] = base + ((in32_val >> 5) & 32767);
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 7) << (15 - 3);
  output[12] = base + tmp;
  output[13] = base + ((in32_val >> 3) & 32767);
  tmp = (in32_val >> 18);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1) << (15 - 1);
  output[14] = base + tmp;
  output[15] = base + ((in32_val >> 1) & 32767);
  output[16] = base + ((in32_val >> 16) & 32767);
  tmp = (in32_val >> 31);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16383) << (15 - 14);
  output[17] = base + tmp;
  output[18] = base + ((in32_val >> 14) & 32767);
  tmp = (in32_val >> 29);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (15 - 12);
  output[19] = base + tmp;
  output[20] = base + ((in32_val >> 12) & 32767);
  tmp = (in32_val >> 27);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1023) << (15 - 10);
  output[21] = base + tmp;
  output[22] = base + ((in32_val >> 10) & 32767);
  tmp = (in32_val >> 25);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (15 - 8);
  output[23] = base + tmp;
  output[24] = base + ((in32_val >> 8) & 32767);
  tmp = (in32_val >> 23);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (15 - 6);
  output[25] = base + tmp;
  output[26] = base + ((in32_val >> 6) & 32767);
  tmp = (in32_val >> 21);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (15 - 4);
  output[27] = base + tmp;
  output[28] = base + ((in32_val >> 4) & 32767);
  tmp = (in32_val >> 19);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (15 - 2);
  output[29] = base + tmp;
  output[30] = base + ((in32_val >> 2) & 32767);
  output[31] = base + ((in32_val >> 17) & 32767);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack16_32(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) << 0;
  tmp |= (input[3] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) << 0;
  tmp |= (input[5] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) << 0;
  tmp |= (input[7] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) << 0;
  tmp |= (input[9] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[10] - base) << 0;
  tmp |= (input[11] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) << 0;
  tmp |= (input[13] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[14] - base) << 0;
  tmp |= (input[15] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[16] - base) << 0;
  tmp |= (input[17] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[18] - base) << 0;
  tmp |= (input[19] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[20] - base) << 0;
  tmp |= (input[21] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[22] - base) << 0;
  tmp |= (input[23] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[24] - base) << 0;
  tmp |= (input[25] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[26] - base) << 0;
  tmp |= (input[27] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[28] - base) << 0;
  tmp |= (input[29] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[30] - base) << 0;
  tmp |= (input[31] - base) << 16;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack16_32(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 65535);
  output[1] = base + ((in32_val >> 16) & 65535);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[2] = base + ((in32_val >> 0) & 65535);
  output[3] = base + ((in32_val >> 16) & 65535);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[4] = base + ((in32_val >> 0) & 65535);
  output[5] = base + ((in32_val >> 16) & 65535);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[6] = base + ((in32_val >> 0) & 65535);
  output[7] = base + ((in32_val >> 16) & 65535);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[8] = base + ((in32_val >> 0) & 65535);
  output[9] = base + ((in32_val >> 16) & 65535);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[10] = base + ((in32_val >> 0) & 65535);
  output[11] = base + ((in32_val >> 16) & 65535);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[12] = base + ((in32_val >> 0) & 65535);
  output[13] = base + ((in32_val >> 16) & 65535);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[14] = base + ((in32_val >> 0) & 65535);
  output[15] = base + ((in32_val >> 16) & 65535);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[16] = base + ((in32_val >> 0) & 65535);
  output[17] = base + ((in32_val >> 16) & 65535);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[18] = base + ((in32_val >> 0) & 65535);
  output[19] = base + ((in32_val >> 16) & 65535);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[20] = base + ((in32_val >> 0) & 65535);
  output[21] = base + ((in32_val >> 16) & 65535);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[22] = base + ((in32_val >> 0) & 65535);
  output[23] = base + ((in32_val >> 16) & 65535);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[24] = base + ((in32_val >> 0) & 65535);
  output[25] = base + ((in32_val >> 16) & 65535);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[26] = base + ((in32_val >> 0) & 65535);
  output[27] = base + ((in32_val >> 16) & 65535);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[28] = base + ((in32_val >> 0) & 65535);
  output[29] = base + ((in32_val >> 16) & 65535);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[30] = base + ((in32_val >> 0) & 65535);
  output[31] = base + ((in32_val >> 16) & 65535);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack17_32(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 17;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (17 - 2);
  tmp |= (input[2] - base) << 2;
  tmp |= (input[3] - base) << 19;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (17 - 4);
  tmp |= (input[4] - base) << 4;
  tmp |= (input[5] - base) << 21;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (17 - 6);
  tmp |= (input[6] - base) << 6;
  tmp |= (input[7] - base) << 23;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (17 - 8);
  tmp |= (input[8] - base) << 8;
  tmp |= (input[9] - base) << 25;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[9] - base) >> (17 - 10);
  tmp |= (input[10] - base) << 10;
  tmp |= (input[11] - base) << 27;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[11] - base) >> (17 - 12);
  tmp |= (input[12] - base) << 12;
  tmp |= (input[13] - base) << 29;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[13] - base) >> (17 - 14);
  tmp |= (input[14] - base) << 14;
  tmp |= (input[15] - base) << 31;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[15] - base) >> (17 - 16);
  tmp |= (input[16] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[16] - base) >> (17 - 1);
  tmp |= (input[17] - base) << 1;
  tmp |= (input[18] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[18] - base) >> (17 - 3);
  tmp |= (input[19] - base) << 3;
  tmp |= (input[20] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[20] - base) >> (17 - 5);
  tmp |= (input[21] - base) << 5;
  tmp |= (input[22] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[22] - base) >> (17 - 7);
  tmp |= (input[23] - base) << 7;
  tmp |= (input[24] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[24] - base) >> (17 - 9);
  tmp |= (input[25] - base) << 9;
  tmp |= (input[26] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[26] - base) >> (17 - 11);
  tmp |= (input[27] - base) << 11;
  tmp |= (input[28] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[28] - base) >> (17 - 13);
  tmp |= (input[29] - base) << 13;
  tmp |= (input[30] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[30] - base) >> (17 - 15);
  tmp |= (input[31] - base) << 15;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack17_32(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 131071);
  tmp = (in32_val >> 17);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (17 - 2);
  output[1] = base + tmp;
  output[2] = base + ((in32_val >> 2) & 131071);
  tmp = (in32_val >> 19);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (17 - 4);
  output[3] = base + tmp;
  output[4] = base + ((in32_val >> 4) & 131071);
  tmp = (in32_val >> 21);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (17 - 6);
  output[5] = base + tmp;
  output[6] = base + ((in32_val >> 6) & 131071);
  tmp = (in32_val >> 23);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (17 - 8);
  output[7] = base + tmp;
  output[8] = base + ((in32_val >> 8) & 131071);
  tmp = (in32_val >> 25);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1023) << (17 - 10);
  output[9] = base + tmp;
  output[10] = base + ((in32_val >> 10) & 131071);
  tmp = (in32_val >> 27);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (17 - 12);
  output[11] = base + tmp;
  output[12] = base + ((in32_val >> 12) & 131071);
  tmp = (in32_val >> 29);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16383) << (17 - 14);
  output[13] = base + tmp;
  output[14] = base + ((in32_val >> 14) & 131071);
  tmp = (in32_val >> 31);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (17 - 16);
  output[15] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1) << (17 - 1);
  output[16] = base + tmp;
  output[17] = base + ((in32_val >> 1) & 131071);
  tmp = (in32_val >> 18);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 7) << (17 - 3);
  output[18] = base + tmp;
  output[19] = base + ((in32_val >> 3) & 131071);
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 31) << (17 - 5);
  output[20] = base + tmp;
  output[21] = base + ((in32_val >> 5) & 131071);
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 127) << (17 - 7);
  output[22] = base + tmp;
  output[23] = base + ((in32_val >> 7) & 131071);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 511) << (17 - 9);
  output[24] = base + tmp;
  output[25] = base + ((in32_val >> 9) & 131071);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 2047) << (17 - 11);
  output[26] = base + tmp;
  output[27] = base + ((in32_val >> 11) & 131071);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 8191) << (17 - 13);
  output[28] = base + tmp;
  output[29] = base + ((in32_val >> 13) & 131071);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 32767) << (17 - 15);
  output[30] = base + tmp;
  output[31] = base + ((in32_val >> 15) & 131071);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack18_32(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (18 - 4);
  tmp |= (input[2] - base) << 4;
  tmp |= (input[3] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (18 - 8);
  tmp |= (input[4] - base) << 8;
  tmp |= (input[5] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (18 - 12);
  tmp |= (input[6] - base) << 12;
  tmp |= (input[7] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (18 - 16);
  tmp |= (input[8] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) >> (18 - 2);
  tmp |= (input[9] - base) << 2;
  tmp |= (input[10] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[10] - base) >> (18 - 6);
  tmp |= (input[11] - base) << 6;
  tmp |= (input[12] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) >> (18 - 10);
  tmp |= (input[13] - base) << 10;
  tmp |= (input[14] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[14] - base) >> (18 - 14);
  tmp |= (input[15] - base) << 14;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[16] - base) << 0;
  tmp |= (input[17] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[17] - base) >> (18 - 4);
  tmp |= (input[18] - base) << 4;
  tmp |= (input[19] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[19] - base) >> (18 - 8);
  tmp |= (input[20] - base) << 8;
  tmp |= (input[21] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[21] - base) >> (18 - 12);
  tmp |= (input[22] - base) << 12;
  tmp |= (input[23] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[23] - base) >> (18 - 16);
  tmp |= (input[24] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[24] - base) >> (18 - 2);
  tmp |= (input[25] - base) << 2;
  tmp |= (input[26] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[26] - base) >> (18 - 6);
  tmp |= (input[27] - base) << 6;
  tmp |= (input[28] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[28] - base) >> (18 - 10);
  tmp |= (input[29] - base) << 10;
  tmp |= (input[30] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[30] - base) >> (18 - 14);
  tmp |= (input[31] - base) << 14;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack18_32(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 262143);
  tmp = (in32_val >> 18);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (18 - 4);
  output[1] = base + tmp;
  output[2] = base + ((in32_val >> 4) & 262143);
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (18 - 8);
  output[3] = base + tmp;
  output[4] = base + ((in32_val >> 8) & 262143);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (18 - 12);
  output[5] = base + tmp;
  output[6] = base + ((in32_val >> 12) & 262143);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (18 - 16);
  output[7] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (18 - 2);
  output[8] = base + tmp;
  output[9] = base + ((in32_val >> 2) & 262143);
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (18 - 6);
  output[10] = base + tmp;
  output[11] = base + ((in32_val >> 6) & 262143);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1023) << (18 - 10);
  output[12] = base + tmp;
  output[13] = base + ((in32_val >> 10) & 262143);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16383) << (18 - 14);
  output[14] = base + tmp;
  output[15] = base + ((in32_val >> 14) & 262143);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[16] = base + ((in32_val >> 0) & 262143);
  tmp = (in32_val >> 18);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (18 - 4);
  output[17] = base + tmp;
  output[18] = base + ((in32_val >> 4) & 262143);
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (18 - 8);
  output[19] = base + tmp;
  output[20] = base + ((in32_val >> 8) & 262143);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (18 - 12);
  output[21] = base + tmp;
  output[22] = base + ((in32_val >> 12) & 262143);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (18 - 16);
  output[23] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (18 - 2);
  output[24] = base + tmp;
  output[25] = base + ((in32_val >> 2) & 262143);
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (18 - 6);
  output[26] = base + tmp;
  output[27] = base + ((in32_val >> 6) & 262143);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1023) << (18 - 10);
  output[28] = base + tmp;
  output[29] = base + ((in32_val >> 10) & 262143);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16383) << (18 - 14);
  output[30] = base + tmp;
  output[31] = base + ((in32_val >> 14) & 262143);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack19_32(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 19;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (19 - 6);
  tmp |= (input[2] - base) << 6;
  tmp |= (input[3] - base) << 25;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (19 - 12);
  tmp |= (input[4] - base) << 12;
  tmp |= (input[5] - base) << 31;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (19 - 18);
  tmp |= (input[6] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (19 - 5);
  tmp |= (input[7] - base) << 5;
  tmp |= (input[8] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) >> (19 - 11);
  tmp |= (input[9] - base) << 11;
  tmp |= (input[10] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[10] - base) >> (19 - 17);
  tmp |= (input[11] - base) << 17;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[11] - base) >> (19 - 4);
  tmp |= (input[12] - base) << 4;
  tmp |= (input[13] - base) << 23;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[13] - base) >> (19 - 10);
  tmp |= (input[14] - base) << 10;
  tmp |= (input[15] - base) << 29;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[15] - base) >> (19 - 16);
  tmp |= (input[16] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[16] - base) >> (19 - 3);
  tmp |= (input[17] - base) << 3;
  tmp |= (input[18] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[18] - base) >> (19 - 9);
  tmp |= (input[19] - base) << 9;
  tmp |= (input[20] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[20] - base) >> (19 - 15);
  tmp |= (input[21] - base) << 15;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[21] - base) >> (19 - 2);
  tmp |= (input[22] - base) << 2;
  tmp |= (input[23] - base) << 21;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[23] - base) >> (19 - 8);
  tmp |= (input[24] - base) << 8;
  tmp |= (input[25] - base) << 27;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[25] - base) >> (19 - 14);
  tmp |= (input[26] - base) << 14;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[26] - base) >> (19 - 1);
  tmp |= (input[27] - base) << 1;
  tmp |= (input[28] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[28] - base) >> (19 - 7);
  tmp |= (input[29] - base) << 7;
  tmp |= (input[30] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[30] - base) >> (19 - 13);
  tmp |= (input[31] - base) << 13;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack19_32(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 524287);
  tmp = (in32_val >> 19);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (19 - 6);
  output[1] = base + tmp;
  output[2] = base + ((in32_val >> 6) & 524287);
  tmp = (in32_val >> 25);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (19 - 12);
  output[3] = base + tmp;
  output[4] = base + ((in32_val >> 12) & 524287);
  tmp = (in32_val >> 31);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 262143) << (19 - 18);
  output[5] = base + tmp;
  tmp = (in32_val >> 18);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 31) << (19 - 5);
  output[6] = base + tmp;
  output[7] = base + ((in32_val >> 5) & 524287);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 2047) << (19 - 11);
  output[8] = base + tmp;
  output[9] = base + ((in32_val >> 11) & 524287);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 131071) << (19 - 17);
  output[10] = base + tmp;
  tmp = (in32_val >> 17);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (19 - 4);
  output[11] = base + tmp;
  output[12] = base + ((in32_val >> 4) & 524287);
  tmp = (in32_val >> 23);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1023) << (19 - 10);
  output[13] = base + tmp;
  output[14] = base + ((in32_val >> 10) & 524287);
  tmp = (in32_val >> 29);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (19 - 16);
  output[15] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 7) << (19 - 3);
  output[16] = base + tmp;
  output[17] = base + ((in32_val >> 3) & 524287);
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 511) << (19 - 9);
  output[18] = base + tmp;
  output[19] = base + ((in32_val >> 9) & 524287);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 32767) << (19 - 15);
  output[20] = base + tmp;
  tmp = (in32_val >> 15);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (19 - 2);
  output[21] = base + tmp;
  output[22] = base + ((in32_val >> 2) & 524287);
  tmp = (in32_val >> 21);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (19 - 8);
  output[23] = base + tmp;
  output[24] = base + ((in32_val >> 8) & 524287);
  tmp = (in32_val >> 27);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16383) << (19 - 14);
  output[25] = base + tmp;
  tmp = (in32_val >> 14);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1) << (19 - 1);
  output[26] = base + tmp;
  output[27] = base + ((in32_val >> 1) & 524287);
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 127) << (19 - 7);
  output[28] = base + tmp;
  output[29] = base + ((in32_val >> 7) & 524287);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 8191) << (19 - 13);
  output[30] = base + tmp;
  output[31] = base + ((in32_val >> 13) & 524287);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack20_32(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (20 - 8);
  tmp |= (input[2] - base) << 8;
  tmp |= (input[3] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (20 - 16);
  tmp |= (input[4] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (20 - 4);
  tmp |= (input[5] - base) << 4;
  tmp |= (input[6] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (20 - 12);
  tmp |= (input[7] - base) << 12;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) << 0;
  tmp |= (input[9] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[9] - base) >> (20 - 8);
  tmp |= (input[10] - base) << 8;
  tmp |= (input[11] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[11] - base) >> (20 - 16);
  tmp |= (input[12] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) >> (20 - 4);
  tmp |= (input[13] - base) << 4;
  tmp |= (input[14] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[14] - base) >> (20 - 12);
  tmp |= (input[15] - base) << 12;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[16] - base) << 0;
  tmp |= (input[17] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[17] - base) >> (20 - 8);
  tmp |= (input[18] - base) << 8;
  tmp |= (input[19] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[19] - base) >> (20 - 16);
  tmp |= (input[20] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[20] - base) >> (20 - 4);
  tmp |= (input[21] - base) << 4;
  tmp |= (input[22] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[22] - base) >> (20 - 12);
  tmp |= (input[23] - base) << 12;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[24] - base) << 0;
  tmp |= (input[25] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[25] - base) >> (20 - 8);
  tmp |= (input[26] - base) << 8;
  tmp |= (input[27] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[27] - base) >> (20 - 16);
  tmp |= (input[28] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[28] - base) >> (20 - 4);
  tmp |= (input[29] - base) << 4;
  tmp |= (input[30] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[30] - base) >> (20 - 12);
  tmp |= (input[31] - base) << 12;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack20_32(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 1048575);
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (20 - 8);
  output[1] = base + tmp;
  output[2] = base + ((in32_val >> 8) & 1048575);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (20 - 16);
  output[3] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (20 - 4);
  output[4] = base + tmp;
  output[5] = base + ((in32_val >> 4) & 1048575);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (20 - 12);
  output[6] = base + tmp;
  output[7] = base + ((in32_val >> 12) & 1048575);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[8] = base + ((in32_val >> 0) & 1048575);
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (20 - 8);
  output[9] = base + tmp;
  output[10] = base + ((in32_val >> 8) & 1048575);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (20 - 16);
  output[11] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (20 - 4);
  output[12] = base + tmp;
  output[13] = base + ((in32_val >> 4) & 1048575);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (20 - 12);
  output[14] = base + tmp;
  output[15] = base + ((in32_val >> 12) & 1048575);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[16] = base + ((in32_val >> 0) & 1048575);
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (20 - 8);
  output[17] = base + tmp;
  output[18] = base + ((in32_val >> 8) & 1048575);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (20 - 16);
  output[19] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (20 - 4);
  output[20] = base + tmp;
  output[21] = base + ((in32_val >> 4) & 1048575);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (20 - 12);
  output[22] = base + tmp;
  output[23] = base + ((in32_val >> 12) & 1048575);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[24] = base + ((in32_val >> 0) & 1048575);
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (20 - 8);
  output[25] = base + tmp;
  output[26] = base + ((in32_val >> 8) & 1048575);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (20 - 16);
  output[27] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (20 - 4);
  output[28] = base + tmp;
  output[29] = base + ((in32_val >> 4) & 1048575);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (20 - 12);
  output[30] = base + tmp;
  output[31] = base + ((in32_val >> 12) & 1048575);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack21_32(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 21;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (21 - 10);
  tmp |= (input[2] - base) << 10;
  tmp |= (input[3] - base) << 31;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (21 - 20);
  tmp |= (input[4] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (21 - 9);
  tmp |= (input[5] - base) << 9;
  tmp |= (input[6] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (21 - 19);
  tmp |= (input[7] - base) << 19;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (21 - 8);
  tmp |= (input[8] - base) << 8;
  tmp |= (input[9] - base) << 29;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[9] - base) >> (21 - 18);
  tmp |= (input[10] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[10] - base) >> (21 - 7);
  tmp |= (input[11] - base) << 7;
  tmp |= (input[12] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) >> (21 - 17);
  tmp |= (input[13] - base) << 17;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[13] - base) >> (21 - 6);
  tmp |= (input[14] - base) << 6;
  tmp |= (input[15] - base) << 27;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[15] - base) >> (21 - 16);
  tmp |= (input[16] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[16] - base) >> (21 - 5);
  tmp |= (input[17] - base) << 5;
  tmp |= (input[18] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[18] - base) >> (21 - 15);
  tmp |= (input[19] - base) << 15;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[19] - base) >> (21 - 4);
  tmp |= (input[20] - base) << 4;
  tmp |= (input[21] - base) << 25;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[21] - base) >> (21 - 14);
  tmp |= (input[22] - base) << 14;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[22] - base) >> (21 - 3);
  tmp |= (input[23] - base) << 3;
  tmp |= (input[24] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[24] - base) >> (21 - 13);
  tmp |= (input[25] - base) << 13;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[25] - base) >> (21 - 2);
  tmp |= (input[26] - base) << 2;
  tmp |= (input[27] - base) << 23;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[27] - base) >> (21 - 12);
  tmp |= (input[28] - base) << 12;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[28] - base) >> (21 - 1);
  tmp |= (input[29] - base) << 1;
  tmp |= (input[30] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[30] - base) >> (21 - 11);
  tmp |= (input[31] - base) << 11;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack21_32(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 2097151);
  tmp = (in32_val >> 21);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1023) << (21 - 10);
  output[1] = base + tmp;
  output[2] = base + ((in32_val >> 10) & 2097151);
  tmp = (in32_val >> 31);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1048575) << (21 - 20);
  output[3] = base + tmp;
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 511) << (21 - 9);
  output[4] = base + tmp;
  output[5] = base + ((in32_val >> 9) & 2097151);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 524287) << (21 - 19);
  output[6] = base + tmp;
  tmp = (in32_val >> 19);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (21 - 8);
  output[7] = base + tmp;
  output[8] = base + ((in32_val >> 8) & 2097151);
  tmp = (in32_val >> 29);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 262143) << (21 - 18);
  output[9] = base + tmp;
  tmp = (in32_val >> 18);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 127) << (21 - 7);
  output[10] = base + tmp;
  output[11] = base + ((in32_val >> 7) & 2097151);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 131071) << (21 - 17);
  output[12] = base + tmp;
  tmp = (in32_val >> 17);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (21 - 6);
  output[13] = base + tmp;
  output[14] = base + ((in32_val >> 6) & 2097151);
  tmp = (in32_val >> 27);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (21 - 16);
  output[15] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 31) << (21 - 5);
  output[16] = base + tmp;
  output[17] = base + ((in32_val >> 5) & 2097151);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 32767) << (21 - 15);
  output[18] = base + tmp;
  tmp = (in32_val >> 15);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (21 - 4);
  output[19] = base + tmp;
  output[20] = base + ((in32_val >> 4) & 2097151);
  tmp = (in32_val >> 25);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16383) << (21 - 14);
  output[21] = base + tmp;
  tmp = (in32_val >> 14);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 7) << (21 - 3);
  output[22] = base + tmp;
  output[23] = base + ((in32_val >> 3) & 2097151);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 8191) << (21 - 13);
  output[24] = base + tmp;
  tmp = (in32_val >> 13);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (21 - 2);
  output[25] = base + tmp;
  output[26] = base + ((in32_val >> 2) & 2097151);
  tmp = (in32_val >> 23);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (21 - 12);
  output[27] = base + tmp;
  tmp = (in32_val >> 12);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1) << (21 - 1);
  output[28] = base + tmp;
  output[29] = base + ((in32_val >> 1) & 2097151);
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 2047) << (21 - 11);
  output[30] = base + tmp;
  output[31] = base + ((in32_val >> 11) & 2097151);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack22_32(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (22 - 12);
  tmp |= (input[2] - base) << 12;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (22 - 2);
  tmp |= (input[3] - base) << 2;
  tmp |= (input[4] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (22 - 14);
  tmp |= (input[5] - base) << 14;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (22 - 4);
  tmp |= (input[6] - base) << 4;
  tmp |= (input[7] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (22 - 16);
  tmp |= (input[8] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) >> (22 - 6);
  tmp |= (input[9] - base) << 6;
  tmp |= (input[10] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[10] - base) >> (22 - 18);
  tmp |= (input[11] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[11] - base) >> (22 - 8);
  tmp |= (input[12] - base) << 8;
  tmp |= (input[13] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[13] - base) >> (22 - 20);
  tmp |= (input[14] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[14] - base) >> (22 - 10);
  tmp |= (input[15] - base) << 10;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[16] - base) << 0;
  tmp |= (input[17] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[17] - base) >> (22 - 12);
  tmp |= (input[18] - base) << 12;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[18] - base) >> (22 - 2);
  tmp |= (input[19] - base) << 2;
  tmp |= (input[20] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[20] - base) >> (22 - 14);
  tmp |= (input[21] - base) << 14;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[21] - base) >> (22 - 4);
  tmp |= (input[22] - base) << 4;
  tmp |= (input[23] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[23] - base) >> (22 - 16);
  tmp |= (input[24] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[24] - base) >> (22 - 6);
  tmp |= (input[25] - base) << 6;
  tmp |= (input[26] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[26] - base) >> (22 - 18);
  tmp |= (input[27] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[27] - base) >> (22 - 8);
  tmp |= (input[28] - base) << 8;
  tmp |= (input[29] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[29] - base) >> (22 - 20);
  tmp |= (input[30] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[30] - base) >> (22 - 10);
  tmp |= (input[31] - base) << 10;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack22_32(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 4194303);
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (22 - 12);
  output[1] = base + tmp;
  tmp = (in32_val >> 12);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (22 - 2);
  output[2] = base + tmp;
  output[3] = base + ((in32_val >> 2) & 4194303);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16383) << (22 - 14);
  output[4] = base + tmp;
  tmp = (in32_val >> 14);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (22 - 4);
  output[5] = base + tmp;
  output[6] = base + ((in32_val >> 4) & 4194303);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (22 - 16);
  output[7] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (22 - 6);
  output[8] = base + tmp;
  output[9] = base + ((in32_val >> 6) & 4194303);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 262143) << (22 - 18);
  output[10] = base + tmp;
  tmp = (in32_val >> 18);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (22 - 8);
  output[11] = base + tmp;
  output[12] = base + ((in32_val >> 8) & 4194303);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1048575) << (22 - 20);
  output[13] = base + tmp;
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1023) << (22 - 10);
  output[14] = base + tmp;
  output[15] = base + ((in32_val >> 10) & 4194303);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[16] = base + ((in32_val >> 0) & 4194303);
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (22 - 12);
  output[17] = base + tmp;
  tmp = (in32_val >> 12);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (22 - 2);
  output[18] = base + tmp;
  output[19] = base + ((in32_val >> 2) & 4194303);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16383) << (22 - 14);
  output[20] = base + tmp;
  tmp = (in32_val >> 14);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (22 - 4);
  output[21] = base + tmp;
  output[22] = base + ((in32_val >> 4) & 4194303);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (22 - 16);
  output[23] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (22 - 6);
  output[24] = base + tmp;
  output[25] = base + ((in32_val >> 6) & 4194303);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 262143) << (22 - 18);
  output[26] = base + tmp;
  tmp = (in32_val >> 18);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (22 - 8);
  output[27] = base + tmp;
  output[28] = base + ((in32_val >> 8) & 4194303);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1048575) << (22 - 20);
  output[29] = base + tmp;
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1023) << (22 - 10);
  output[30] = base + tmp;
  output[31] = base + ((in32_val >> 10) & 4194303);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack23_32(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 23;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (23 - 14);
  tmp |= (input[2] - base) << 14;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (23 - 5);
  tmp |= (input[3] - base) << 5;
  tmp |= (input[4] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (23 - 19);
  tmp |= (input[5] - base) << 19;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (23 - 10);
  tmp |= (input[6] - base) << 10;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (23 - 1);
  tmp |= (input[7] - base) << 1;
  tmp |= (input[8] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) >> (23 - 15);
  tmp |= (input[9] - base) << 15;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[9] - base) >> (23 - 6);
  tmp |= (input[10] - base) << 6;
  tmp |= (input[11] - base) << 29;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[11] - base) >> (23 - 20);
  tmp |= (input[12] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) >> (23 - 11);
  tmp |= (input[13] - base) << 11;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[13] - base) >> (23 - 2);
  tmp |= (input[14] - base) << 2;
  tmp |= (input[15] - base) << 25;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[15] - base) >> (23 - 16);
  tmp |= (input[16] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[16] - base) >> (23 - 7);
  tmp |= (input[17] - base) << 7;
  tmp |= (input[18] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[18] - base) >> (23 - 21);
  tmp |= (input[19] - base) << 21;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[19] - base) >> (23 - 12);
  tmp |= (input[20] - base) << 12;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[20] - base) >> (23 - 3);
  tmp |= (input[21] - base) << 3;
  tmp |= (input[22] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[22] - base) >> (23 - 17);
  tmp |= (input[23] - base) << 17;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[23] - base) >> (23 - 8);
  tmp |= (input[24] - base) << 8;
  tmp |= (input[25] - base) << 31;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[25] - base) >> (23 - 22);
  tmp |= (input[26] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[26] - base) >> (23 - 13);
  tmp |= (input[27] - base) << 13;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[27] - base) >> (23 - 4);
  tmp |= (input[28] - base) << 4;
  tmp |= (input[29] - base) << 27;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[29] - base) >> (23 - 18);
  tmp |= (input[30] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[30] - base) >> (23 - 9);
  tmp |= (input[31] - base) << 9;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack23_32(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 8388607);
  tmp = (in32_val >> 23);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16383) << (23 - 14);
  output[1] = base + tmp;
  tmp = (in32_val >> 14);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 31) << (23 - 5);
  output[2] = base + tmp;
  output[3] = base + ((in32_val >> 5) & 8388607);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 524287) << (23 - 19);
  output[4] = base + tmp;
  tmp = (in32_val >> 19);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1023) << (23 - 10);
  output[5] = base + tmp;
  tmp = (in32_val >> 10);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1) << (23 - 1);
  output[6] = base + tmp;
  output[7] = base + ((in32_val >> 1) & 8388607);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 32767) << (23 - 15);
  output[8] = base + tmp;
  tmp = (in32_val >> 15);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (23 - 6);
  output[9] = base + tmp;
  output[10] = base + ((in32_val >> 6) & 8388607);
  tmp = (in32_val >> 29);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1048575) << (23 - 20);
  output[11] = base + tmp;
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 2047) << (23 - 11);
  output[12] = base + tmp;
  tmp = (in32_val >> 11);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (23 - 2);
  output[13] = base + tmp;
  output[14] = base + ((in32_val >> 2) & 8388607);
  tmp = (in32_val >> 25);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (23 - 16);
  output[15] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 127) << (23 - 7);
  output[16] = base + tmp;
  output[17] = base + ((in32_val >> 7) & 8388607);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 2097151) << (23 - 21);
  output[18] = base + tmp;
  tmp = (in32_val >> 21);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (23 - 12);
  output[19] = base + tmp;
  tmp = (in32_val >> 12);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 7) << (23 - 3);
  output[20] = base + tmp;
  output[21] = base + ((in32_val >> 3) & 8388607);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 131071) << (23 - 17);
  output[22] = base + tmp;
  tmp = (in32_val >> 17);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (23 - 8);
  output[23] = base + tmp;
  output[24] = base + ((in32_val >> 8) & 8388607);
  tmp = (in32_val >> 31);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4194303) << (23 - 22);
  output[25] = base + tmp;
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 8191) << (23 - 13);
  output[26] = base + tmp;
  tmp = (in32_val >> 13);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (23 - 4);
  output[27] = base + tmp;
  output[28] = base + ((in32_val >> 4) & 8388607);
  tmp = (in32_val >> 27);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 262143) << (23 - 18);
  output[29] = base + tmp;
  tmp = (in32_val >> 18);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 511) << (23 - 9);
  output[30] = base + tmp;
  output[31] = base + ((in32_val >> 9) & 8388607);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack24_32(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (24 - 16);
  tmp |= (input[2] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (24 - 8);
  tmp |= (input[3] - base) << 8;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) << 0;
  tmp |= (input[5] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (24 - 16);
  tmp |= (input[6] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (24 - 8);
  tmp |= (input[7] - base) << 8;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) << 0;
  tmp |= (input[9] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[9] - base) >> (24 - 16);
  tmp |= (input[10] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[10] - base) >> (24 - 8);
  tmp |= (input[11] - base) << 8;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) << 0;
  tmp |= (input[13] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[13] - base) >> (24 - 16);
  tmp |= (input[14] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[14] - base) >> (24 - 8);
  tmp |= (input[15] - base) << 8;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[16] - base) << 0;
  tmp |= (input[17] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[17] - base) >> (24 - 16);
  tmp |= (input[18] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[18] - base) >> (24 - 8);
  tmp |= (input[19] - base) << 8;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[20] - base) << 0;
  tmp |= (input[21] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[21] - base) >> (24 - 16);
  tmp |= (input[22] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[22] - base) >> (24 - 8);
  tmp |= (input[23] - base) << 8;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[24] - base) << 0;
  tmp |= (input[25] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[25] - base) >> (24 - 16);
  tmp |= (input[26] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[26] - base) >> (24 - 8);
  tmp |= (input[27] - base) << 8;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[28] - base) << 0;
  tmp |= (input[29] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[29] - base) >> (24 - 16);
  tmp |= (input[30] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[30] - base) >> (24 - 8);
  tmp |= (input[31] - base) << 8;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack24_32(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 16777215);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (24 - 16);
  output[1] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (24 - 8);
  output[2] = base + tmp;
  output[3] = base + ((in32_val >> 8) & 16777215);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[4] = base + ((in32_val >> 0) & 16777215);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (24 - 16);
  output[5] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (24 - 8);
  output[6] = base + tmp;
  output[7] = base + ((in32_val >> 8) & 16777215);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[8] = base + ((in32_val >> 0) & 16777215);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (24 - 16);
  output[9] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (24 - 8);
  output[10] = base + tmp;
  output[11] = base + ((in32_val >> 8) & 16777215);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[12] = base + ((in32_val >> 0) & 16777215);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (24 - 16);
  output[13] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (24 - 8);
  output[14] = base + tmp;
  output[15] = base + ((in32_val >> 8) & 16777215);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[16] = base + ((in32_val >> 0) & 16777215);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (24 - 16);
  output[17] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (24 - 8);
  output[18] = base + tmp;
  output[19] = base + ((in32_val >> 8) & 16777215);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[20] = base + ((in32_val >> 0) & 16777215);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (24 - 16);
  output[21] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (24 - 8);
  output[22] = base + tmp;
  output[23] = base + ((in32_val >> 8) & 16777215);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[24] = base + ((in32_val >> 0) & 16777215);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (24 - 16);
  output[25] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (24 - 8);
  output[26] = base + tmp;
  output[27] = base + ((in32_val >> 8) & 16777215);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[28] = base + ((in32_val >> 0) & 16777215);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (24 - 16);
  output[29] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (24 - 8);
  output[30] = base + tmp;
  output[31] = base + ((in32_val >> 8) & 16777215);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack25_32(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 25;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (25 - 18);
  tmp |= (input[2] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (25 - 11);
  tmp |= (input[3] - base) << 11;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (25 - 4);
  tmp |= (input[4] - base) << 4;
  tmp |= (input[5] - base) << 29;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (25 - 22);
  tmp |= (input[6] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (25 - 15);
  tmp |= (input[7] - base) << 15;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (25 - 8);
  tmp |= (input[8] - base) << 8;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) >> (25 - 1);
  tmp |= (input[9] - base) << 1;
  tmp |= (input[10] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[10] - base) >> (25 - 19);
  tmp |= (input[11] - base) << 19;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[11] - base) >> (25 - 12);
  tmp |= (input[12] - base) << 12;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) >> (25 - 5);
  tmp |= (input[13] - base) << 5;
  tmp |= (input[14] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[14] - base) >> (25 - 23);
  tmp |= (input[15] - base) << 23;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[15] - base) >> (25 - 16);
  tmp |= (input[16] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[16] - base) >> (25 - 9);
  tmp |= (input[17] - base) << 9;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[17] - base) >> (25 - 2);
  tmp |= (input[18] - base) << 2;
  tmp |= (input[19] - base) << 27;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[19] - base) >> (25 - 20);
  tmp |= (input[20] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[20] - base) >> (25 - 13);
  tmp |= (input[21] - base) << 13;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[21] - base) >> (25 - 6);
  tmp |= (input[22] - base) << 6;
  tmp |= (input[23] - base) << 31;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[23] - base) >> (25 - 24);
  tmp |= (input[24] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[24] - base) >> (25 - 17);
  tmp |= (input[25] - base) << 17;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[25] - base) >> (25 - 10);
  tmp |= (input[26] - base) << 10;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[26] - base) >> (25 - 3);
  tmp |= (input[27] - base) << 3;
  tmp |= (input[28] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[28] - base) >> (25 - 21);
  tmp |= (input[29] - base) << 21;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[29] - base) >> (25 - 14);
  tmp |= (input[30] - base) << 14;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[30] - base) >> (25 - 7);
  tmp |= (input[31] - base) << 7;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack25_32(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 33554431);
  tmp = (in32_val >> 25);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 262143) << (25 - 18);
  output[1] = base + tmp;
  tmp = (in32_val >> 18);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 2047) << (25 - 11);
  output[2] = base + tmp;
  tmp = (in32_val >> 11);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (25 - 4);
  output[3] = base + tmp;
  output[4] = base + ((in32_val >> 4) & 33554431);
  tmp = (in32_val >> 29);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4194303) << (25 - 22);
  output[5] = base + tmp;
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 32767) << (25 - 15);
  output[6] = base + tmp;
  tmp = (in32_val >> 15);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (25 - 8);
  output[7] = base + tmp;
  tmp = (in32_val >> 8);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1) << (25 - 1);
  output[8] = base + tmp;
  output[9] = base + ((in32_val >> 1) & 33554431);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 524287) << (25 - 19);
  output[10] = base + tmp;
  tmp = (in32_val >> 19);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (25 - 12);
  output[11] = base + tmp;
  tmp = (in32_val >> 12);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 31) << (25 - 5);
  output[12] = base + tmp;
  output[13] = base + ((in32_val >> 5) & 33554431);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 8388607) << (25 - 23);
  output[14] = base + tmp;
  tmp = (in32_val >> 23);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (25 - 16);
  output[15] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 511) << (25 - 9);
  output[16] = base + tmp;
  tmp = (in32_val >> 9);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (25 - 2);
  output[17] = base + tmp;
  output[18] = base + ((in32_val >> 2) & 33554431);
  tmp = (in32_val >> 27);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1048575) << (25 - 20);
  output[19] = base + tmp;
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 8191) << (25 - 13);
  output[20] = base + tmp;
  tmp = (in32_val >> 13);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (25 - 6);
  output[21] = base + tmp;
  output[22] = base + ((in32_val >> 6) & 33554431);
  tmp = (in32_val >> 31);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16777215) << (25 - 24);
  output[23] = base + tmp;
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 131071) << (25 - 17);
  output[24] = base + tmp;
  tmp = (in32_val >> 17);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1023) << (25 - 10);
  output[25] = base + tmp;
  tmp = (in32_val >> 10);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 7) << (25 - 3);
  output[26] = base + tmp;
  output[27] = base + ((in32_val >> 3) & 33554431);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 2097151) << (25 - 21);
  output[28] = base + tmp;
  tmp = (in32_val >> 21);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16383) << (25 - 14);
  output[29] = base + tmp;
  tmp = (in32_val >> 14);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 127) << (25 - 7);
  output[30] = base + tmp;
  output[31] = base + ((in32_val >> 7) & 33554431);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack26_32(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (26 - 20);
  tmp |= (input[2] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (26 - 14);
  tmp |= (input[3] - base) << 14;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (26 - 8);
  tmp |= (input[4] - base) << 8;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (26 - 2);
  tmp |= (input[5] - base) << 2;
  tmp |= (input[6] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (26 - 22);
  tmp |= (input[7] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (26 - 16);
  tmp |= (input[8] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) >> (26 - 10);
  tmp |= (input[9] - base) << 10;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[9] - base) >> (26 - 4);
  tmp |= (input[10] - base) << 4;
  tmp |= (input[11] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[11] - base) >> (26 - 24);
  tmp |= (input[12] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) >> (26 - 18);
  tmp |= (input[13] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[13] - base) >> (26 - 12);
  tmp |= (input[14] - base) << 12;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[14] - base) >> (26 - 6);
  tmp |= (input[15] - base) << 6;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[16] - base) << 0;
  tmp |= (input[17] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[17] - base) >> (26 - 20);
  tmp |= (input[18] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[18] - base) >> (26 - 14);
  tmp |= (input[19] - base) << 14;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[19] - base) >> (26 - 8);
  tmp |= (input[20] - base) << 8;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[20] - base) >> (26 - 2);
  tmp |= (input[21] - base) << 2;
  tmp |= (input[22] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[22] - base) >> (26 - 22);
  tmp |= (input[23] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[23] - base) >> (26 - 16);
  tmp |= (input[24] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[24] - base) >> (26 - 10);
  tmp |= (input[25] - base) << 10;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[25] - base) >> (26 - 4);
  tmp |= (input[26] - base) << 4;
  tmp |= (input[27] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[27] - base) >> (26 - 24);
  tmp |= (input[28] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[28] - base) >> (26 - 18);
  tmp |= (input[29] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[29] - base) >> (26 - 12);
  tmp |= (input[30] - base) << 12;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[30] - base) >> (26 - 6);
  tmp |= (input[31] - base) << 6;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack26_32(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 67108863);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1048575) << (26 - 20);
  output[1] = base + tmp;
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16383) << (26 - 14);
  output[2] = base + tmp;
  tmp = (in32_val >> 14);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (26 - 8);
  output[3] = base + tmp;
  tmp = (in32_val >> 8);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (26 - 2);
  output[4] = base + tmp;
  output[5] = base + ((in32_val >> 2) & 67108863);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4194303) << (26 - 22);
  output[6] = base + tmp;
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (26 - 16);
  output[7] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1023) << (26 - 10);
  output[8] = base + tmp;
  tmp = (in32_val >> 10);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (26 - 4);
  output[9] = base + tmp;
  output[10] = base + ((in32_val >> 4) & 67108863);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16777215) << (26 - 24);
  output[11] = base + tmp;
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 262143) << (26 - 18);
  output[12] = base + tmp;
  tmp = (in32_val >> 18);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (26 - 12);
  output[13] = base + tmp;
  tmp = (in32_val >> 12);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (26 - 6);
  output[14] = base + tmp;
  output[15] = base + ((in32_val >> 6) & 67108863);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[16] = base + ((in32_val >> 0) & 67108863);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1048575) << (26 - 20);
  output[17] = base + tmp;
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16383) << (26 - 14);
  output[18] = base + tmp;
  tmp = (in32_val >> 14);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (26 - 8);
  output[19] = base + tmp;
  tmp = (in32_val >> 8);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (26 - 2);
  output[20] = base + tmp;
  output[21] = base + ((in32_val >> 2) & 67108863);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4194303) << (26 - 22);
  output[22] = base + tmp;
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (26 - 16);
  output[23] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1023) << (26 - 10);
  output[24] = base + tmp;
  tmp = (in32_val >> 10);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (26 - 4);
  output[25] = base + tmp;
  output[26] = base + ((in32_val >> 4) & 67108863);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16777215) << (26 - 24);
  output[27] = base + tmp;
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 262143) << (26 - 18);
  output[28] = base + tmp;
  tmp = (in32_val >> 18);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (26 - 12);
  output[29] = base + tmp;
  tmp = (in32_val >> 12);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (26 - 6);
  output[30] = base + tmp;
  output[31] = base + ((in32_val >> 6) & 67108863);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack27_32(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 27;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (27 - 22);
  tmp |= (input[2] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (27 - 17);
  tmp |= (input[3] - base) << 17;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (27 - 12);
  tmp |= (input[4] - base) << 12;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (27 - 7);
  tmp |= (input[5] - base) << 7;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (27 - 2);
  tmp |= (input[6] - base) << 2;
  tmp |= (input[7] - base) << 29;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (27 - 24);
  tmp |= (input[8] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) >> (27 - 19);
  tmp |= (input[9] - base) << 19;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[9] - base) >> (27 - 14);
  tmp |= (input[10] - base) << 14;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[10] - base) >> (27 - 9);
  tmp |= (input[11] - base) << 9;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[11] - base) >> (27 - 4);
  tmp |= (input[12] - base) << 4;
  tmp |= (input[13] - base) << 31;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[13] - base) >> (27 - 26);
  tmp |= (input[14] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[14] - base) >> (27 - 21);
  tmp |= (input[15] - base) << 21;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[15] - base) >> (27 - 16);
  tmp |= (input[16] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[16] - base) >> (27 - 11);
  tmp |= (input[17] - base) << 11;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[17] - base) >> (27 - 6);
  tmp |= (input[18] - base) << 6;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[18] - base) >> (27 - 1);
  tmp |= (input[19] - base) << 1;
  tmp |= (input[20] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[20] - base) >> (27 - 23);
  tmp |= (input[21] - base) << 23;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[21] - base) >> (27 - 18);
  tmp |= (input[22] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[22] - base) >> (27 - 13);
  tmp |= (input[23] - base) << 13;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[23] - base) >> (27 - 8);
  tmp |= (input[24] - base) << 8;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[24] - base) >> (27 - 3);
  tmp |= (input[25] - base) << 3;
  tmp |= (input[26] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[26] - base) >> (27 - 25);
  tmp |= (input[27] - base) << 25;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[27] - base) >> (27 - 20);
  tmp |= (input[28] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[28] - base) >> (27 - 15);
  tmp |= (input[29] - base) << 15;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[29] - base) >> (27 - 10);
  tmp |= (input[30] - base) << 10;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[30] - base) >> (27 - 5);
  tmp |= (input[31] - base) << 5;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack27_32(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 134217727);
  tmp = (in32_val >> 27);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4194303) << (27 - 22);
  output[1] = base + tmp;
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 131071) << (27 - 17);
  output[2] = base + tmp;
  tmp = (in32_val >> 17);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (27 - 12);
  output[3] = base + tmp;
  tmp = (in32_val >> 12);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 127) << (27 - 7);
  output[4] = base + tmp;
  tmp = (in32_val >> 7);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (27 - 2);
  output[5] = base + tmp;
  output[6] = base + ((in32_val >> 2) & 134217727);
  tmp = (in32_val >> 29);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16777215) << (27 - 24);
  output[7] = base + tmp;
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 524287) << (27 - 19);
  output[8] = base + tmp;
  tmp = (in32_val >> 19);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16383) << (27 - 14);
  output[9] = base + tmp;
  tmp = (in32_val >> 14);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 511) << (27 - 9);
  output[10] = base + tmp;
  tmp = (in32_val >> 9);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (27 - 4);
  output[11] = base + tmp;
  output[12] = base + ((in32_val >> 4) & 134217727);
  tmp = (in32_val >> 31);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 67108863) << (27 - 26);
  output[13] = base + tmp;
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 2097151) << (27 - 21);
  output[14] = base + tmp;
  tmp = (in32_val >> 21);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (27 - 16);
  output[15] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 2047) << (27 - 11);
  output[16] = base + tmp;
  tmp = (in32_val >> 11);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (27 - 6);
  output[17] = base + tmp;
  tmp = (in32_val >> 6);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1) << (27 - 1);
  output[18] = base + tmp;
  output[19] = base + ((in32_val >> 1) & 134217727);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 8388607) << (27 - 23);
  output[20] = base + tmp;
  tmp = (in32_val >> 23);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 262143) << (27 - 18);
  output[21] = base + tmp;
  tmp = (in32_val >> 18);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 8191) << (27 - 13);
  output[22] = base + tmp;
  tmp = (in32_val >> 13);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (27 - 8);
  output[23] = base + tmp;
  tmp = (in32_val >> 8);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 7) << (27 - 3);
  output[24] = base + tmp;
  output[25] = base + ((in32_val >> 3) & 134217727);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 33554431) << (27 - 25);
  output[26] = base + tmp;
  tmp = (in32_val >> 25);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1048575) << (27 - 20);
  output[27] = base + tmp;
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 32767) << (27 - 15);
  output[28] = base + tmp;
  tmp = (in32_val >> 15);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1023) << (27 - 10);
  output[29] = base + tmp;
  tmp = (in32_val >> 10);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 31) << (27 - 5);
  output[30] = base + tmp;
  output[31] = base + ((in32_val >> 5) & 134217727);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack28_32(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (28 - 24);
  tmp |= (input[2] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (28 - 20);
  tmp |= (input[3] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (28 - 16);
  tmp |= (input[4] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (28 - 12);
  tmp |= (input[5] - base) << 12;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (28 - 8);
  tmp |= (input[6] - base) << 8;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (28 - 4);
  tmp |= (input[7] - base) << 4;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) << 0;
  tmp |= (input[9] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[9] - base) >> (28 - 24);
  tmp |= (input[10] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[10] - base) >> (28 - 20);
  tmp |= (input[11] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[11] - base) >> (28 - 16);
  tmp |= (input[12] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) >> (28 - 12);
  tmp |= (input[13] - base) << 12;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[13] - base) >> (28 - 8);
  tmp |= (input[14] - base) << 8;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[14] - base) >> (28 - 4);
  tmp |= (input[15] - base) << 4;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[16] - base) << 0;
  tmp |= (input[17] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[17] - base) >> (28 - 24);
  tmp |= (input[18] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[18] - base) >> (28 - 20);
  tmp |= (input[19] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[19] - base) >> (28 - 16);
  tmp |= (input[20] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[20] - base) >> (28 - 12);
  tmp |= (input[21] - base) << 12;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[21] - base) >> (28 - 8);
  tmp |= (input[22] - base) << 8;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[22] - base) >> (28 - 4);
  tmp |= (input[23] - base) << 4;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[24] - base) << 0;
  tmp |= (input[25] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[25] - base) >> (28 - 24);
  tmp |= (input[26] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[26] - base) >> (28 - 20);
  tmp |= (input[27] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[27] - base) >> (28 - 16);
  tmp |= (input[28] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[28] - base) >> (28 - 12);
  tmp |= (input[29] - base) << 12;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[29] - base) >> (28 - 8);
  tmp |= (input[30] - base) << 8;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[30] - base) >> (28 - 4);
  tmp |= (input[31] - base) << 4;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack28_32(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 268435455);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16777215) << (28 - 24);
  output[1] = base + tmp;
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1048575) << (28 - 20);
  output[2] = base + tmp;
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (28 - 16);
  output[3] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (28 - 12);
  output[4] = base + tmp;
  tmp = (in32_val >> 12);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (28 - 8);
  output[5] = base + tmp;
  tmp = (in32_val >> 8);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (28 - 4);
  output[6] = base + tmp;
  output[7] = base + ((in32_val >> 4) & 268435455);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[8] = base + ((in32_val >> 0) & 268435455);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16777215) << (28 - 24);
  output[9] = base + tmp;
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1048575) << (28 - 20);
  output[10] = base + tmp;
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (28 - 16);
  output[11] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (28 - 12);
  output[12] = base + tmp;
  tmp = (in32_val >> 12);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (28 - 8);
  output[13] = base + tmp;
  tmp = (in32_val >> 8);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (28 - 4);
  output[14] = base + tmp;
  output[15] = base + ((in32_val >> 4) & 268435455);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[16] = base + ((in32_val >> 0) & 268435455);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16777215) << (28 - 24);
  output[17] = base + tmp;
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1048575) << (28 - 20);
  output[18] = base + tmp;
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (28 - 16);
  output[19] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (28 - 12);
  output[20] = base + tmp;
  tmp = (in32_val >> 12);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (28 - 8);
  output[21] = base + tmp;
  tmp = (in32_val >> 8);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (28 - 4);
  output[22] = base + tmp;
  output[23] = base + ((in32_val >> 4) & 268435455);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[24] = base + ((in32_val >> 0) & 268435455);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16777215) << (28 - 24);
  output[25] = base + tmp;
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1048575) << (28 - 20);
  output[26] = base + tmp;
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (28 - 16);
  output[27] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (28 - 12);
  output[28] = base + tmp;
  tmp = (in32_val >> 12);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (28 - 8);
  output[29] = base + tmp;
  tmp = (in32_val >> 8);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (28 - 4);
  output[30] = base + tmp;
  output[31] = base + ((in32_val >> 4) & 268435455);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack29_32(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 29;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (29 - 26);
  tmp |= (input[2] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (29 - 23);
  tmp |= (input[3] - base) << 23;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (29 - 20);
  tmp |= (input[4] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (29 - 17);
  tmp |= (input[5] - base) << 17;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (29 - 14);
  tmp |= (input[6] - base) << 14;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (29 - 11);
  tmp |= (input[7] - base) << 11;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (29 - 8);
  tmp |= (input[8] - base) << 8;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) >> (29 - 5);
  tmp |= (input[9] - base) << 5;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[9] - base) >> (29 - 2);
  tmp |= (input[10] - base) << 2;
  tmp |= (input[11] - base) << 31;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[11] - base) >> (29 - 28);
  tmp |= (input[12] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) >> (29 - 25);
  tmp |= (input[13] - base) << 25;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[13] - base) >> (29 - 22);
  tmp |= (input[14] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[14] - base) >> (29 - 19);
  tmp |= (input[15] - base) << 19;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[15] - base) >> (29 - 16);
  tmp |= (input[16] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[16] - base) >> (29 - 13);
  tmp |= (input[17] - base) << 13;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[17] - base) >> (29 - 10);
  tmp |= (input[18] - base) << 10;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[18] - base) >> (29 - 7);
  tmp |= (input[19] - base) << 7;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[19] - base) >> (29 - 4);
  tmp |= (input[20] - base) << 4;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[20] - base) >> (29 - 1);
  tmp |= (input[21] - base) << 1;
  tmp |= (input[22] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[22] - base) >> (29 - 27);
  tmp |= (input[23] - base) << 27;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[23] - base) >> (29 - 24);
  tmp |= (input[24] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[24] - base) >> (29 - 21);
  tmp |= (input[25] - base) << 21;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[25] - base) >> (29 - 18);
  tmp |= (input[26] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[26] - base) >> (29 - 15);
  tmp |= (input[27] - base) << 15;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[27] - base) >> (29 - 12);
  tmp |= (input[28] - base) << 12;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[28] - base) >> (29 - 9);
  tmp |= (input[29] - base) << 9;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[29] - base) >> (29 - 6);
  tmp |= (input[30] - base) << 6;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[30] - base) >> (29 - 3);
  tmp |= (input[31] - base) << 3;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack29_32(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 536870911);
  tmp = (in32_val >> 29);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 67108863) << (29 - 26);
  output[1] = base + tmp;
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 8388607) << (29 - 23);
  output[2] = base + tmp;
  tmp = (in32_val >> 23);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1048575) << (29 - 20);
  output[3] = base + tmp;
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 131071) << (29 - 17);
  output[4] = base + tmp;
  tmp = (in32_val >> 17);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16383) << (29 - 14);
  output[5] = base + tmp;
  tmp = (in32_val >> 14);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 2047) << (29 - 11);
  output[6] = base + tmp;
  tmp = (in32_val >> 11);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (29 - 8);
  output[7] = base + tmp;
  tmp = (in32_val >> 8);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 31) << (29 - 5);
  output[8] = base + tmp;
  tmp = (in32_val >> 5);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (29 - 2);
  output[9] = base + tmp;
  output[10] = base + ((in32_val >> 2) & 536870911);
  tmp = (in32_val >> 31);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 268435455) << (29 - 28);
  output[11] = base + tmp;
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 33554431) << (29 - 25);
  output[12] = base + tmp;
  tmp = (in32_val >> 25);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4194303) << (29 - 22);
  output[13] = base + tmp;
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 524287) << (29 - 19);
  output[14] = base + tmp;
  tmp = (in32_val >> 19);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (29 - 16);
  output[15] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 8191) << (29 - 13);
  output[16] = base + tmp;
  tmp = (in32_val >> 13);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1023) << (29 - 10);
  output[17] = base + tmp;
  tmp = (in32_val >> 10);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 127) << (29 - 7);
  output[18] = base + tmp;
  tmp = (in32_val >> 7);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (29 - 4);
  output[19] = base + tmp;
  tmp = (in32_val >> 4);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1) << (29 - 1);
  output[20] = base + tmp;
  output[21] = base + ((in32_val >> 1) & 536870911);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 134217727) << (29 - 27);
  output[22] = base + tmp;
  tmp = (in32_val >> 27);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16777215) << (29 - 24);
  output[23] = base + tmp;
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 2097151) << (29 - 21);
  output[24] = base + tmp;
  tmp = (in32_val >> 21);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 262143) << (29 - 18);
  output[25] = base + tmp;
  tmp = (in32_val >> 18);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 32767) << (29 - 15);
  output[26] = base + tmp;
  tmp = (in32_val >> 15);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (29 - 12);
  output[27] = base + tmp;
  tmp = (in32_val >> 12);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 511) << (29 - 9);
  output[28] = base + tmp;
  tmp = (in32_val >> 9);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (29 - 6);
  output[29] = base + tmp;
  tmp = (in32_val >> 6);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 7) << (29 - 3);
  output[30] = base + tmp;
  output[31] = base + ((in32_val >> 3) & 536870911);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack30_32(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (30 - 28);
  tmp |= (input[2] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (30 - 26);
  tmp |= (input[3] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (30 - 24);
  tmp |= (input[4] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (30 - 22);
  tmp |= (input[5] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (30 - 20);
  tmp |= (input[6] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (30 - 18);
  tmp |= (input[7] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (30 - 16);
  tmp |= (input[8] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) >> (30 - 14);
  tmp |= (input[9] - base) << 14;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[9] - base) >> (30 - 12);
  tmp |= (input[10] - base) << 12;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[10] - base) >> (30 - 10);
  tmp |= (input[11] - base) << 10;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[11] - base) >> (30 - 8);
  tmp |= (input[12] - base) << 8;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) >> (30 - 6);
  tmp |= (input[13] - base) << 6;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[13] - base) >> (30 - 4);
  tmp |= (input[14] - base) << 4;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[14] - base) >> (30 - 2);
  tmp |= (input[15] - base) << 2;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[16] - base) << 0;
  tmp |= (input[17] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[17] - base) >> (30 - 28);
  tmp |= (input[18] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[18] - base) >> (30 - 26);
  tmp |= (input[19] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[19] - base) >> (30 - 24);
  tmp |= (input[20] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[20] - base) >> (30 - 22);
  tmp |= (input[21] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[21] - base) >> (30 - 20);
  tmp |= (input[22] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[22] - base) >> (30 - 18);
  tmp |= (input[23] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[23] - base) >> (30 - 16);
  tmp |= (input[24] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[24] - base) >> (30 - 14);
  tmp |= (input[25] - base) << 14;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[25] - base) >> (30 - 12);
  tmp |= (input[26] - base) << 12;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[26] - base) >> (30 - 10);
  tmp |= (input[27] - base) << 10;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[27] - base) >> (30 - 8);
  tmp |= (input[28] - base) << 8;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[28] - base) >> (30 - 6);
  tmp |= (input[29] - base) << 6;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[29] - base) >> (30 - 4);
  tmp |= (input[30] - base) << 4;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[30] - base) >> (30 - 2);
  tmp |= (input[31] - base) << 2;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack30_32(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 1073741823);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 268435455) << (30 - 28);
  output[1] = base + tmp;
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 67108863) << (30 - 26);
  output[2] = base + tmp;
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16777215) << (30 - 24);
  output[3] = base + tmp;
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4194303) << (30 - 22);
  output[4] = base + tmp;
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1048575) << (30 - 20);
  output[5] = base + tmp;
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 262143) << (30 - 18);
  output[6] = base + tmp;
  tmp = (in32_val >> 18);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (30 - 16);
  output[7] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16383) << (30 - 14);
  output[8] = base + tmp;
  tmp = (in32_val >> 14);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (30 - 12);
  output[9] = base + tmp;
  tmp = (in32_val >> 12);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1023) << (30 - 10);
  output[10] = base + tmp;
  tmp = (in32_val >> 10);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (30 - 8);
  output[11] = base + tmp;
  tmp = (in32_val >> 8);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (30 - 6);
  output[12] = base + tmp;
  tmp = (in32_val >> 6);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (30 - 4);
  output[13] = base + tmp;
  tmp = (in32_val >> 4);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (30 - 2);
  output[14] = base + tmp;
  output[15] = base + ((in32_val >> 2) & 1073741823);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[16] = base + ((in32_val >> 0) & 1073741823);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 268435455) << (30 - 28);
  output[17] = base + tmp;
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 67108863) << (30 - 26);
  output[18] = base + tmp;
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16777215) << (30 - 24);
  output[19] = base + tmp;
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4194303) << (30 - 22);
  output[20] = base + tmp;
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1048575) << (30 - 20);
  output[21] = base + tmp;
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 262143) << (30 - 18);
  output[22] = base + tmp;
  tmp = (in32_val >> 18);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (30 - 16);
  output[23] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16383) << (30 - 14);
  output[24] = base + tmp;
  tmp = (in32_val >> 14);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (30 - 12);
  output[25] = base + tmp;
  tmp = (in32_val >> 12);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1023) << (30 - 10);
  output[26] = base + tmp;
  tmp = (in32_val >> 10);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (30 - 8);
  output[27] = base + tmp;
  tmp = (in32_val >> 8);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (30 - 6);
  output[28] = base + tmp;
  tmp = (in32_val >> 6);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (30 - 4);
  output[29] = base + tmp;
  tmp = (in32_val >> 4);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (30 - 2);
  output[30] = base + tmp;
  output[31] = base + ((in32_val >> 2) & 1073741823);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack31_32(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 31;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (31 - 30);
  tmp |= (input[2] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (31 - 29);
  tmp |= (input[3] - base) << 29;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (31 - 28);
  tmp |= (input[4] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (31 - 27);
  tmp |= (input[5] - base) << 27;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (31 - 26);
  tmp |= (input[6] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (31 - 25);
  tmp |= (input[7] - base) << 25;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (31 - 24);
  tmp |= (input[8] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) >> (31 - 23);
  tmp |= (input[9] - base) << 23;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[9] - base) >> (31 - 22);
  tmp |= (input[10] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[10] - base) >> (31 - 21);
  tmp |= (input[11] - base) << 21;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[11] - base) >> (31 - 20);
  tmp |= (input[12] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) >> (31 - 19);
  tmp |= (input[13] - base) << 19;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[13] - base) >> (31 - 18);
  tmp |= (input[14] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[14] - base) >> (31 - 17);
  tmp |= (input[15] - base) << 17;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[15] - base) >> (31 - 16);
  tmp |= (input[16] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[16] - base) >> (31 - 15);
  tmp |= (input[17] - base) << 15;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[17] - base) >> (31 - 14);
  tmp |= (input[18] - base) << 14;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[18] - base) >> (31 - 13);
  tmp |= (input[19] - base) << 13;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[19] - base) >> (31 - 12);
  tmp |= (input[20] - base) << 12;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[20] - base) >> (31 - 11);
  tmp |= (input[21] - base) << 11;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[21] - base) >> (31 - 10);
  tmp |= (input[22] - base) << 10;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[22] - base) >> (31 - 9);
  tmp |= (input[23] - base) << 9;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[23] - base) >> (31 - 8);
  tmp |= (input[24] - base) << 8;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[24] - base) >> (31 - 7);
  tmp |= (input[25] - base) << 7;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[25] - base) >> (31 - 6);
  tmp |= (input[26] - base) << 6;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[26] - base) >> (31 - 5);
  tmp |= (input[27] - base) << 5;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[27] - base) >> (31 - 4);
  tmp |= (input[28] - base) << 4;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[28] - base) >> (31 - 3);
  tmp |= (input[29] - base) << 3;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[29] - base) >> (31 - 2);
  tmp |= (input[30] - base) << 2;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[30] - base) >> (31 - 1);
  tmp |= (input[31] - base) << 1;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack31_32(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 2147483647);
  tmp = (in32_val >> 31);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1073741823) << (31 - 30);
  output[1] = base + tmp;
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 536870911) << (31 - 29);
  output[2] = base + tmp;
  tmp = (in32_val >> 29);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 268435455) << (31 - 28);
  output[3] = base + tmp;
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 134217727) << (31 - 27);
  output[4] = base + tmp;
  tmp = (in32_val >> 27);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 67108863) << (31 - 26);
  output[5] = base + tmp;
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 33554431) << (31 - 25);
  output[6] = base + tmp;
  tmp = (in32_val >> 25);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16777215) << (31 - 24);
  output[7] = base + tmp;
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 8388607) << (31 - 23);
  output[8] = base + tmp;
  tmp = (in32_val >> 23);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4194303) << (31 - 22);
  output[9] = base + tmp;
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 2097151) << (31 - 21);
  output[10] = base + tmp;
  tmp = (in32_val >> 21);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1048575) << (31 - 20);
  output[11] = base + tmp;
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 524287) << (31 - 19);
  output[12] = base + tmp;
  tmp = (in32_val >> 19);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 262143) << (31 - 18);
  output[13] = base + tmp;
  tmp = (in32_val >> 18);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 131071) << (31 - 17);
  output[14] = base + tmp;
  tmp = (in32_val >> 17);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (31 - 16);
  output[15] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 32767) << (31 - 15);
  output[16] = base + tmp;
  tmp = (in32_val >> 15);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16383) << (31 - 14);
  output[17] = base + tmp;
  tmp = (in32_val >> 14);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 8191) << (31 - 13);
  output[18] = base + tmp;
  tmp = (in32_val >> 13);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (31 - 12);
  output[19] = base + tmp;
  tmp = (in32_val >> 12);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 2047) << (31 - 11);
  output[20] = base + tmp;
  tmp = (in32_val >> 11);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1023) << (31 - 10);
  output[21] = base + tmp;
  tmp = (in32_val >> 10);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 511) << (31 - 9);
  output[22] = base + tmp;
  tmp = (in32_val >> 9);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (31 - 8);
  output[23] = base + tmp;
  tmp = (in32_val >> 8);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 127) << (31 - 7);
  output[24] = base + tmp;
  tmp = (in32_val >> 7);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (31 - 6);
  output[25] = base + tmp;
  tmp = (in32_val >> 6);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 31) << (31 - 5);
  output[26] = base + tmp;
  tmp = (in32_val >> 5);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (31 - 4);
  output[27] = base + tmp;
  tmp = (in32_val >> 4);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 7) << (31 - 3);
  output[28] = base + tmp;
  tmp = (in32_val >> 3);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (31 - 2);
  output[29] = base + tmp;
  tmp = (in32_val >> 2);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1) << (31 - 1);
  output[30] = base + tmp;
  output[31] = base + ((in32_val >> 1) & 2147483647);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack32_32(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  for i in 0..32 {
    let val = input[i] - base;
    output[i*4..(i+1)*4].copy_from_slice(&val.to_ne_bytes());
  }
  return 32 * 4;
}
pub fn unpack32_32(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  for i in 0..32 {
    let val = u32::from_ne_bytes(input[i*4..(i+1)*4].try_into().unwrap());
    output[i] = base + val;
  }
  return 32 * 4;
}
pub fn pack1_16(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 1;
  tmp |= (input[2] - base) << 2;
  tmp |= (input[3] - base) << 3;
  tmp |= (input[4] - base) << 4;
  tmp |= (input[5] - base) << 5;
  tmp |= (input[6] - base) << 6;
  tmp |= (input[7] - base) << 7;
  tmp |= (input[8] - base) << 8;
  tmp |= (input[9] - base) << 9;
  tmp |= (input[10] - base) << 10;
  tmp |= (input[11] - base) << 11;
  tmp |= (input[12] - base) << 12;
  tmp |= (input[13] - base) << 13;
  tmp |= (input[14] - base) << 14;
  tmp |= (input[15] - base) << 15;
  /* remaining: 16 bits */
  output[offset..offset+2].copy_from_slice(&tmp.to_ne_bytes()[..2]);
  offset += 2;
  return offset as u32;
}
pub fn unpack1_16(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 1);
  output[1] = base + ((in32_val >> 1) & 1);
  output[2] = base + ((in32_val >> 2) & 1);
  output[3] = base + ((in32_val >> 3) & 1);
  output[4] = base + ((in32_val >> 4) & 1);
  output[5] = base + ((in32_val >> 5) & 1);
  output[6] = base + ((in32_val >> 6) & 1);
  output[7] = base + ((in32_val >> 7) & 1);
  output[8] = base + ((in32_val >> 8) & 1);
  output[9] = base + ((in32_val >> 9) & 1);
  output[10] = base + ((in32_val >> 10) & 1);
  output[11] = base + ((in32_val >> 11) & 1);
  output[12] = base + ((in32_val >> 12) & 1);
  output[13] = base + ((in32_val >> 13) & 1);
  output[14] = base + ((in32_val >> 14) & 1);
  output[15] = base + ((in32_val >> 15) & 1);
  let consumed = offset - 2;
  return consumed as u32;
}
pub fn pack2_16(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 2;
  tmp |= (input[2] - base) << 4;
  tmp |= (input[3] - base) << 6;
  tmp |= (input[4] - base) << 8;
  tmp |= (input[5] - base) << 10;
  tmp |= (input[6] - base) << 12;
  tmp |= (input[7] - base) << 14;
  tmp |= (input[8] - base) << 16;
  tmp |= (input[9] - base) << 18;
  tmp |= (input[10] - base) << 20;
  tmp |= (input[11] - base) << 22;
  tmp |= (input[12] - base) << 24;
  tmp |= (input[13] - base) << 26;
  tmp |= (input[14] - base) << 28;
  tmp |= (input[15] - base) << 30;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack2_16(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 3);
  output[1] = base + ((in32_val >> 2) & 3);
  output[2] = base + ((in32_val >> 4) & 3);
  output[3] = base + ((in32_val >> 6) & 3);
  output[4] = base + ((in32_val >> 8) & 3);
  output[5] = base + ((in32_val >> 10) & 3);
  output[6] = base + ((in32_val >> 12) & 3);
  output[7] = base + ((in32_val >> 14) & 3);
  output[8] = base + ((in32_val >> 16) & 3);
  output[9] = base + ((in32_val >> 18) & 3);
  output[10] = base + ((in32_val >> 20) & 3);
  output[11] = base + ((in32_val >> 22) & 3);
  output[12] = base + ((in32_val >> 24) & 3);
  output[13] = base + ((in32_val >> 26) & 3);
  output[14] = base + ((in32_val >> 28) & 3);
  output[15] = base + ((in32_val >> 30) & 3);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack3_16(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 3;
  tmp |= (input[2] - base) << 6;
  tmp |= (input[3] - base) << 9;
  tmp |= (input[4] - base) << 12;
  tmp |= (input[5] - base) << 15;
  tmp |= (input[6] - base) << 18;
  tmp |= (input[7] - base) << 21;
  tmp |= (input[8] - base) << 24;
  tmp |= (input[9] - base) << 27;
  tmp |= (input[10] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[10] - base) >> (3 - 1);
  tmp |= (input[11] - base) << 1;
  tmp |= (input[12] - base) << 4;
  tmp |= (input[13] - base) << 7;
  tmp |= (input[14] - base) << 10;
  tmp |= (input[15] - base) << 13;
  /* remaining: 16 bits */
  output[offset..offset+2].copy_from_slice(&tmp.to_ne_bytes()[..2]);
  offset += 2;
  return offset as u32;
}
pub fn unpack3_16(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 7);
  output[1] = base + ((in32_val >> 3) & 7);
  output[2] = base + ((in32_val >> 6) & 7);
  output[3] = base + ((in32_val >> 9) & 7);
  output[4] = base + ((in32_val >> 12) & 7);
  output[5] = base + ((in32_val >> 15) & 7);
  output[6] = base + ((in32_val >> 18) & 7);
  output[7] = base + ((in32_val >> 21) & 7);
  output[8] = base + ((in32_val >> 24) & 7);
  output[9] = base + ((in32_val >> 27) & 7);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1) << (3 - 1);
  output[10] = base + tmp;
  output[11] = base + ((in32_val >> 1) & 7);
  output[12] = base + ((in32_val >> 4) & 7);
  output[13] = base + ((in32_val >> 7) & 7);
  output[14] = base + ((in32_val >> 10) & 7);
  output[15] = base + ((in32_val >> 13) & 7);
  let consumed = offset - 2;
  return consumed as u32;
}
pub fn pack4_16(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 4;
  tmp |= (input[2] - base) << 8;
  tmp |= (input[3] - base) << 12;
  tmp |= (input[4] - base) << 16;
  tmp |= (input[5] - base) << 20;
  tmp |= (input[6] - base) << 24;
  tmp |= (input[7] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) << 0;
  tmp |= (input[9] - base) << 4;
  tmp |= (input[10] - base) << 8;
  tmp |= (input[11] - base) << 12;
  tmp |= (input[12] - base) << 16;
  tmp |= (input[13] - base) << 20;
  tmp |= (input[14] - base) << 24;
  tmp |= (input[15] - base) << 28;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack4_16(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 15);
  output[1] = base + ((in32_val >> 4) & 15);
  output[2] = base + ((in32_val >> 8) & 15);
  output[3] = base + ((in32_val >> 12) & 15);
  output[4] = base + ((in32_val >> 16) & 15);
  output[5] = base + ((in32_val >> 20) & 15);
  output[6] = base + ((in32_val >> 24) & 15);
  output[7] = base + ((in32_val >> 28) & 15);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[8] = base + ((in32_val >> 0) & 15);
  output[9] = base + ((in32_val >> 4) & 15);
  output[10] = base + ((in32_val >> 8) & 15);
  output[11] = base + ((in32_val >> 12) & 15);
  output[12] = base + ((in32_val >> 16) & 15);
  output[13] = base + ((in32_val >> 20) & 15);
  output[14] = base + ((in32_val >> 24) & 15);
  output[15] = base + ((in32_val >> 28) & 15);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack5_16(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 5;
  tmp |= (input[2] - base) << 10;
  tmp |= (input[3] - base) << 15;
  tmp |= (input[4] - base) << 20;
  tmp |= (input[5] - base) << 25;
  tmp |= (input[6] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (5 - 3);
  tmp |= (input[7] - base) << 3;
  tmp |= (input[8] - base) << 8;
  tmp |= (input[9] - base) << 13;
  tmp |= (input[10] - base) << 18;
  tmp |= (input[11] - base) << 23;
  tmp |= (input[12] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) >> (5 - 1);
  tmp |= (input[13] - base) << 1;
  tmp |= (input[14] - base) << 6;
  tmp |= (input[15] - base) << 11;
  /* remaining: 16 bits */
  output[offset..offset+2].copy_from_slice(&tmp.to_ne_bytes()[..2]);
  offset += 2;
  return offset as u32;
}
pub fn unpack5_16(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 31);
  output[1] = base + ((in32_val >> 5) & 31);
  output[2] = base + ((in32_val >> 10) & 31);
  output[3] = base + ((in32_val >> 15) & 31);
  output[4] = base + ((in32_val >> 20) & 31);
  output[5] = base + ((in32_val >> 25) & 31);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 7) << (5 - 3);
  output[6] = base + tmp;
  output[7] = base + ((in32_val >> 3) & 31);
  output[8] = base + ((in32_val >> 8) & 31);
  output[9] = base + ((in32_val >> 13) & 31);
  output[10] = base + ((in32_val >> 18) & 31);
  output[11] = base + ((in32_val >> 23) & 31);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1) << (5 - 1);
  output[12] = base + tmp;
  output[13] = base + ((in32_val >> 1) & 31);
  output[14] = base + ((in32_val >> 6) & 31);
  output[15] = base + ((in32_val >> 11) & 31);
  let consumed = offset - 2;
  return consumed as u32;
}
pub fn pack6_16(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 6;
  tmp |= (input[2] - base) << 12;
  tmp |= (input[3] - base) << 18;
  tmp |= (input[4] - base) << 24;
  tmp |= (input[5] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (6 - 4);
  tmp |= (input[6] - base) << 4;
  tmp |= (input[7] - base) << 10;
  tmp |= (input[8] - base) << 16;
  tmp |= (input[9] - base) << 22;
  tmp |= (input[10] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[10] - base) >> (6 - 2);
  tmp |= (input[11] - base) << 2;
  tmp |= (input[12] - base) << 8;
  tmp |= (input[13] - base) << 14;
  tmp |= (input[14] - base) << 20;
  tmp |= (input[15] - base) << 26;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack6_16(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 63);
  output[1] = base + ((in32_val >> 6) & 63);
  output[2] = base + ((in32_val >> 12) & 63);
  output[3] = base + ((in32_val >> 18) & 63);
  output[4] = base + ((in32_val >> 24) & 63);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (6 - 4);
  output[5] = base + tmp;
  output[6] = base + ((in32_val >> 4) & 63);
  output[7] = base + ((in32_val >> 10) & 63);
  output[8] = base + ((in32_val >> 16) & 63);
  output[9] = base + ((in32_val >> 22) & 63);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (6 - 2);
  output[10] = base + tmp;
  output[11] = base + ((in32_val >> 2) & 63);
  output[12] = base + ((in32_val >> 8) & 63);
  output[13] = base + ((in32_val >> 14) & 63);
  output[14] = base + ((in32_val >> 20) & 63);
  output[15] = base + ((in32_val >> 26) & 63);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack7_16(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 7;
  tmp |= (input[2] - base) << 14;
  tmp |= (input[3] - base) << 21;
  tmp |= (input[4] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (7 - 3);
  tmp |= (input[5] - base) << 3;
  tmp |= (input[6] - base) << 10;
  tmp |= (input[7] - base) << 17;
  tmp |= (input[8] - base) << 24;
  tmp |= (input[9] - base) << 31;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[9] - base) >> (7 - 6);
  tmp |= (input[10] - base) << 6;
  tmp |= (input[11] - base) << 13;
  tmp |= (input[12] - base) << 20;
  tmp |= (input[13] - base) << 27;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[13] - base) >> (7 - 2);
  tmp |= (input[14] - base) << 2;
  tmp |= (input[15] - base) << 9;
  /* remaining: 16 bits */
  output[offset..offset+2].copy_from_slice(&tmp.to_ne_bytes()[..2]);
  offset += 2;
  return offset as u32;
}
pub fn unpack7_16(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 127);
  output[1] = base + ((in32_val >> 7) & 127);
  output[2] = base + ((in32_val >> 14) & 127);
  output[3] = base + ((in32_val >> 21) & 127);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 7) << (7 - 3);
  output[4] = base + tmp;
  output[5] = base + ((in32_val >> 3) & 127);
  output[6] = base + ((in32_val >> 10) & 127);
  output[7] = base + ((in32_val >> 17) & 127);
  output[8] = base + ((in32_val >> 24) & 127);
  tmp = (in32_val >> 31);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (7 - 6);
  output[9] = base + tmp;
  output[10] = base + ((in32_val >> 6) & 127);
  output[11] = base + ((in32_val >> 13) & 127);
  output[12] = base + ((in32_val >> 20) & 127);
  tmp = (in32_val >> 27);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (7 - 2);
  output[13] = base + tmp;
  output[14] = base + ((in32_val >> 2) & 127);
  output[15] = base + ((in32_val >> 9) & 127);
  let consumed = offset - 2;
  return consumed as u32;
}
pub fn pack8_16(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 8;
  tmp |= (input[2] - base) << 16;
  tmp |= (input[3] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) << 0;
  tmp |= (input[5] - base) << 8;
  tmp |= (input[6] - base) << 16;
  tmp |= (input[7] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) << 0;
  tmp |= (input[9] - base) << 8;
  tmp |= (input[10] - base) << 16;
  tmp |= (input[11] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) << 0;
  tmp |= (input[13] - base) << 8;
  tmp |= (input[14] - base) << 16;
  tmp |= (input[15] - base) << 24;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack8_16(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 255);
  output[1] = base + ((in32_val >> 8) & 255);
  output[2] = base + ((in32_val >> 16) & 255);
  output[3] = base + ((in32_val >> 24) & 255);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[4] = base + ((in32_val >> 0) & 255);
  output[5] = base + ((in32_val >> 8) & 255);
  output[6] = base + ((in32_val >> 16) & 255);
  output[7] = base + ((in32_val >> 24) & 255);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[8] = base + ((in32_val >> 0) & 255);
  output[9] = base + ((in32_val >> 8) & 255);
  output[10] = base + ((in32_val >> 16) & 255);
  output[11] = base + ((in32_val >> 24) & 255);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[12] = base + ((in32_val >> 0) & 255);
  output[13] = base + ((in32_val >> 8) & 255);
  output[14] = base + ((in32_val >> 16) & 255);
  output[15] = base + ((in32_val >> 24) & 255);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack9_16(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 9;
  tmp |= (input[2] - base) << 18;
  tmp |= (input[3] - base) << 27;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (9 - 4);
  tmp |= (input[4] - base) << 4;
  tmp |= (input[5] - base) << 13;
  tmp |= (input[6] - base) << 22;
  tmp |= (input[7] - base) << 31;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (9 - 8);
  tmp |= (input[8] - base) << 8;
  tmp |= (input[9] - base) << 17;
  tmp |= (input[10] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[10] - base) >> (9 - 3);
  tmp |= (input[11] - base) << 3;
  tmp |= (input[12] - base) << 12;
  tmp |= (input[13] - base) << 21;
  tmp |= (input[14] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[14] - base) >> (9 - 7);
  tmp |= (input[15] - base) << 7;
  /* remaining: 16 bits */
  output[offset..offset+2].copy_from_slice(&tmp.to_ne_bytes()[..2]);
  offset += 2;
  return offset as u32;
}
pub fn unpack9_16(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 511);
  output[1] = base + ((in32_val >> 9) & 511);
  output[2] = base + ((in32_val >> 18) & 511);
  tmp = (in32_val >> 27);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (9 - 4);
  output[3] = base + tmp;
  output[4] = base + ((in32_val >> 4) & 511);
  output[5] = base + ((in32_val >> 13) & 511);
  output[6] = base + ((in32_val >> 22) & 511);
  tmp = (in32_val >> 31);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (9 - 8);
  output[7] = base + tmp;
  output[8] = base + ((in32_val >> 8) & 511);
  output[9] = base + ((in32_val >> 17) & 511);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 7) << (9 - 3);
  output[10] = base + tmp;
  output[11] = base + ((in32_val >> 3) & 511);
  output[12] = base + ((in32_val >> 12) & 511);
  output[13] = base + ((in32_val >> 21) & 511);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 127) << (9 - 7);
  output[14] = base + tmp;
  output[15] = base + ((in32_val >> 7) & 511);
  let consumed = offset - 2;
  return consumed as u32;
}
pub fn pack10_16(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 10;
  tmp |= (input[2] - base) << 20;
  tmp |= (input[3] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (10 - 8);
  tmp |= (input[4] - base) << 8;
  tmp |= (input[5] - base) << 18;
  tmp |= (input[6] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (10 - 6);
  tmp |= (input[7] - base) << 6;
  tmp |= (input[8] - base) << 16;
  tmp |= (input[9] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[9] - base) >> (10 - 4);
  tmp |= (input[10] - base) << 4;
  tmp |= (input[11] - base) << 14;
  tmp |= (input[12] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) >> (10 - 2);
  tmp |= (input[13] - base) << 2;
  tmp |= (input[14] - base) << 12;
  tmp |= (input[15] - base) << 22;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack10_16(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 1023);
  output[1] = base + ((in32_val >> 10) & 1023);
  output[2] = base + ((in32_val >> 20) & 1023);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (10 - 8);
  output[3] = base + tmp;
  output[4] = base + ((in32_val >> 8) & 1023);
  output[5] = base + ((in32_val >> 18) & 1023);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (10 - 6);
  output[6] = base + tmp;
  output[7] = base + ((in32_val >> 6) & 1023);
  output[8] = base + ((in32_val >> 16) & 1023);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (10 - 4);
  output[9] = base + tmp;
  output[10] = base + ((in32_val >> 4) & 1023);
  output[11] = base + ((in32_val >> 14) & 1023);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (10 - 2);
  output[12] = base + tmp;
  output[13] = base + ((in32_val >> 2) & 1023);
  output[14] = base + ((in32_val >> 12) & 1023);
  output[15] = base + ((in32_val >> 22) & 1023);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack11_16(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 11;
  tmp |= (input[2] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (11 - 1);
  tmp |= (input[3] - base) << 1;
  tmp |= (input[4] - base) << 12;
  tmp |= (input[5] - base) << 23;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (11 - 2);
  tmp |= (input[6] - base) << 2;
  tmp |= (input[7] - base) << 13;
  tmp |= (input[8] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) >> (11 - 3);
  tmp |= (input[9] - base) << 3;
  tmp |= (input[10] - base) << 14;
  tmp |= (input[11] - base) << 25;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[11] - base) >> (11 - 4);
  tmp |= (input[12] - base) << 4;
  tmp |= (input[13] - base) << 15;
  tmp |= (input[14] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[14] - base) >> (11 - 5);
  tmp |= (input[15] - base) << 5;
  /* remaining: 16 bits */
  output[offset..offset+2].copy_from_slice(&tmp.to_ne_bytes()[..2]);
  offset += 2;
  return offset as u32;
}
pub fn unpack11_16(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 2047);
  output[1] = base + ((in32_val >> 11) & 2047);
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1) << (11 - 1);
  output[2] = base + tmp;
  output[3] = base + ((in32_val >> 1) & 2047);
  output[4] = base + ((in32_val >> 12) & 2047);
  tmp = (in32_val >> 23);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (11 - 2);
  output[5] = base + tmp;
  output[6] = base + ((in32_val >> 2) & 2047);
  output[7] = base + ((in32_val >> 13) & 2047);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 7) << (11 - 3);
  output[8] = base + tmp;
  output[9] = base + ((in32_val >> 3) & 2047);
  output[10] = base + ((in32_val >> 14) & 2047);
  tmp = (in32_val >> 25);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (11 - 4);
  output[11] = base + tmp;
  output[12] = base + ((in32_val >> 4) & 2047);
  output[13] = base + ((in32_val >> 15) & 2047);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 31) << (11 - 5);
  output[14] = base + tmp;
  output[15] = base + ((in32_val >> 5) & 2047);
  let consumed = offset - 2;
  return consumed as u32;
}
pub fn pack12_16(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 12;
  tmp |= (input[2] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (12 - 4);
  tmp |= (input[3] - base) << 4;
  tmp |= (input[4] - base) << 16;
  tmp |= (input[5] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (12 - 8);
  tmp |= (input[6] - base) << 8;
  tmp |= (input[7] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) << 0;
  tmp |= (input[9] - base) << 12;
  tmp |= (input[10] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[10] - base) >> (12 - 4);
  tmp |= (input[11] - base) << 4;
  tmp |= (input[12] - base) << 16;
  tmp |= (input[13] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[13] - base) >> (12 - 8);
  tmp |= (input[14] - base) << 8;
  tmp |= (input[15] - base) << 20;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack12_16(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 4095);
  output[1] = base + ((in32_val >> 12) & 4095);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (12 - 4);
  output[2] = base + tmp;
  output[3] = base + ((in32_val >> 4) & 4095);
  output[4] = base + ((in32_val >> 16) & 4095);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (12 - 8);
  output[5] = base + tmp;
  output[6] = base + ((in32_val >> 8) & 4095);
  output[7] = base + ((in32_val >> 20) & 4095);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[8] = base + ((in32_val >> 0) & 4095);
  output[9] = base + ((in32_val >> 12) & 4095);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (12 - 4);
  output[10] = base + tmp;
  output[11] = base + ((in32_val >> 4) & 4095);
  output[12] = base + ((in32_val >> 16) & 4095);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (12 - 8);
  output[13] = base + tmp;
  output[14] = base + ((in32_val >> 8) & 4095);
  output[15] = base + ((in32_val >> 20) & 4095);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack13_16(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 13;
  tmp |= (input[2] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (13 - 7);
  tmp |= (input[3] - base) << 7;
  tmp |= (input[4] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (13 - 1);
  tmp |= (input[5] - base) << 1;
  tmp |= (input[6] - base) << 14;
  tmp |= (input[7] - base) << 27;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (13 - 8);
  tmp |= (input[8] - base) << 8;
  tmp |= (input[9] - base) << 21;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[9] - base) >> (13 - 2);
  tmp |= (input[10] - base) << 2;
  tmp |= (input[11] - base) << 15;
  tmp |= (input[12] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) >> (13 - 9);
  tmp |= (input[13] - base) << 9;
  tmp |= (input[14] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[14] - base) >> (13 - 3);
  tmp |= (input[15] - base) << 3;
  /* remaining: 16 bits */
  output[offset..offset+2].copy_from_slice(&tmp.to_ne_bytes()[..2]);
  offset += 2;
  return offset as u32;
}
pub fn unpack13_16(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 8191);
  output[1] = base + ((in32_val >> 13) & 8191);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 127) << (13 - 7);
  output[2] = base + tmp;
  output[3] = base + ((in32_val >> 7) & 8191);
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1) << (13 - 1);
  output[4] = base + tmp;
  output[5] = base + ((in32_val >> 1) & 8191);
  output[6] = base + ((in32_val >> 14) & 8191);
  tmp = (in32_val >> 27);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (13 - 8);
  output[7] = base + tmp;
  output[8] = base + ((in32_val >> 8) & 8191);
  tmp = (in32_val >> 21);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (13 - 2);
  output[9] = base + tmp;
  output[10] = base + ((in32_val >> 2) & 8191);
  output[11] = base + ((in32_val >> 15) & 8191);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 511) << (13 - 9);
  output[12] = base + tmp;
  output[13] = base + ((in32_val >> 9) & 8191);
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 7) << (13 - 3);
  output[14] = base + tmp;
  output[15] = base + ((in32_val >> 3) & 8191);
  let consumed = offset - 2;
  return consumed as u32;
}
pub fn pack14_16(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 14;
  tmp |= (input[2] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (14 - 10);
  tmp |= (input[3] - base) << 10;
  tmp |= (input[4] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (14 - 6);
  tmp |= (input[5] - base) << 6;
  tmp |= (input[6] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (14 - 2);
  tmp |= (input[7] - base) << 2;
  tmp |= (input[8] - base) << 16;
  tmp |= (input[9] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[9] - base) >> (14 - 12);
  tmp |= (input[10] - base) << 12;
  tmp |= (input[11] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[11] - base) >> (14 - 8);
  tmp |= (input[12] - base) << 8;
  tmp |= (input[13] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[13] - base) >> (14 - 4);
  tmp |= (input[14] - base) << 4;
  tmp |= (input[15] - base) << 18;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack14_16(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 16383);
  output[1] = base + ((in32_val >> 14) & 16383);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1023) << (14 - 10);
  output[2] = base + tmp;
  output[3] = base + ((in32_val >> 10) & 16383);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (14 - 6);
  output[4] = base + tmp;
  output[5] = base + ((in32_val >> 6) & 16383);
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (14 - 2);
  output[6] = base + tmp;
  output[7] = base + ((in32_val >> 2) & 16383);
  output[8] = base + ((in32_val >> 16) & 16383);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (14 - 12);
  output[9] = base + tmp;
  output[10] = base + ((in32_val >> 12) & 16383);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (14 - 8);
  output[11] = base + tmp;
  output[12] = base + ((in32_val >> 8) & 16383);
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (14 - 4);
  output[13] = base + tmp;
  output[14] = base + ((in32_val >> 4) & 16383);
  output[15] = base + ((in32_val >> 18) & 16383);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack15_16(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 15;
  tmp |= (input[2] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (15 - 13);
  tmp |= (input[3] - base) << 13;
  tmp |= (input[4] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (15 - 11);
  tmp |= (input[5] - base) << 11;
  tmp |= (input[6] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (15 - 9);
  tmp |= (input[7] - base) << 9;
  tmp |= (input[8] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) >> (15 - 7);
  tmp |= (input[9] - base) << 7;
  tmp |= (input[10] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[10] - base) >> (15 - 5);
  tmp |= (input[11] - base) << 5;
  tmp |= (input[12] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) >> (15 - 3);
  tmp |= (input[13] - base) << 3;
  tmp |= (input[14] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[14] - base) >> (15 - 1);
  tmp |= (input[15] - base) << 1;
  /* remaining: 16 bits */
  output[offset..offset+2].copy_from_slice(&tmp.to_ne_bytes()[..2]);
  offset += 2;
  return offset as u32;
}
pub fn unpack15_16(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 32767);
  output[1] = base + ((in32_val >> 15) & 32767);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 8191) << (15 - 13);
  output[2] = base + tmp;
  output[3] = base + ((in32_val >> 13) & 32767);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 2047) << (15 - 11);
  output[4] = base + tmp;
  output[5] = base + ((in32_val >> 11) & 32767);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 511) << (15 - 9);
  output[6] = base + tmp;
  output[7] = base + ((in32_val >> 9) & 32767);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 127) << (15 - 7);
  output[8] = base + tmp;
  output[9] = base + ((in32_val >> 7) & 32767);
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 31) << (15 - 5);
  output[10] = base + tmp;
  output[11] = base + ((in32_val >> 5) & 32767);
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 7) << (15 - 3);
  output[12] = base + tmp;
  output[13] = base + ((in32_val >> 3) & 32767);
  tmp = (in32_val >> 18);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1) << (15 - 1);
  output[14] = base + tmp;
  output[15] = base + ((in32_val >> 1) & 32767);
  let consumed = offset - 2;
  return consumed as u32;
}
pub fn pack16_16(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) << 0;
  tmp |= (input[3] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) << 0;
  tmp |= (input[5] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) << 0;
  tmp |= (input[7] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) << 0;
  tmp |= (input[9] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[10] - base) << 0;
  tmp |= (input[11] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) << 0;
  tmp |= (input[13] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[14] - base) << 0;
  tmp |= (input[15] - base) << 16;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack16_16(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 65535);
  output[1] = base + ((in32_val >> 16) & 65535);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[2] = base + ((in32_val >> 0) & 65535);
  output[3] = base + ((in32_val >> 16) & 65535);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[4] = base + ((in32_val >> 0) & 65535);
  output[5] = base + ((in32_val >> 16) & 65535);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[6] = base + ((in32_val >> 0) & 65535);
  output[7] = base + ((in32_val >> 16) & 65535);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[8] = base + ((in32_val >> 0) & 65535);
  output[9] = base + ((in32_val >> 16) & 65535);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[10] = base + ((in32_val >> 0) & 65535);
  output[11] = base + ((in32_val >> 16) & 65535);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[12] = base + ((in32_val >> 0) & 65535);
  output[13] = base + ((in32_val >> 16) & 65535);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[14] = base + ((in32_val >> 0) & 65535);
  output[15] = base + ((in32_val >> 16) & 65535);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack17_16(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 17;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (17 - 2);
  tmp |= (input[2] - base) << 2;
  tmp |= (input[3] - base) << 19;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (17 - 4);
  tmp |= (input[4] - base) << 4;
  tmp |= (input[5] - base) << 21;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (17 - 6);
  tmp |= (input[6] - base) << 6;
  tmp |= (input[7] - base) << 23;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (17 - 8);
  tmp |= (input[8] - base) << 8;
  tmp |= (input[9] - base) << 25;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[9] - base) >> (17 - 10);
  tmp |= (input[10] - base) << 10;
  tmp |= (input[11] - base) << 27;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[11] - base) >> (17 - 12);
  tmp |= (input[12] - base) << 12;
  tmp |= (input[13] - base) << 29;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[13] - base) >> (17 - 14);
  tmp |= (input[14] - base) << 14;
  tmp |= (input[15] - base) << 31;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[15] - base) >> (17 - 16);
  /* remaining: 16 bits */
  output[offset..offset+2].copy_from_slice(&tmp.to_ne_bytes()[..2]);
  offset += 2;
  return offset as u32;
}
pub fn unpack17_16(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 131071);
  tmp = (in32_val >> 17);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (17 - 2);
  output[1] = base + tmp;
  output[2] = base + ((in32_val >> 2) & 131071);
  tmp = (in32_val >> 19);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (17 - 4);
  output[3] = base + tmp;
  output[4] = base + ((in32_val >> 4) & 131071);
  tmp = (in32_val >> 21);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (17 - 6);
  output[5] = base + tmp;
  output[6] = base + ((in32_val >> 6) & 131071);
  tmp = (in32_val >> 23);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (17 - 8);
  output[7] = base + tmp;
  output[8] = base + ((in32_val >> 8) & 131071);
  tmp = (in32_val >> 25);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1023) << (17 - 10);
  output[9] = base + tmp;
  output[10] = base + ((in32_val >> 10) & 131071);
  tmp = (in32_val >> 27);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (17 - 12);
  output[11] = base + tmp;
  output[12] = base + ((in32_val >> 12) & 131071);
  tmp = (in32_val >> 29);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16383) << (17 - 14);
  output[13] = base + tmp;
  output[14] = base + ((in32_val >> 14) & 131071);
  tmp = (in32_val >> 31);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (17 - 16);
  output[15] = base + tmp;
  let consumed = offset - 2;
  return consumed as u32;
}
pub fn pack18_16(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (18 - 4);
  tmp |= (input[2] - base) << 4;
  tmp |= (input[3] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (18 - 8);
  tmp |= (input[4] - base) << 8;
  tmp |= (input[5] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (18 - 12);
  tmp |= (input[6] - base) << 12;
  tmp |= (input[7] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (18 - 16);
  tmp |= (input[8] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) >> (18 - 2);
  tmp |= (input[9] - base) << 2;
  tmp |= (input[10] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[10] - base) >> (18 - 6);
  tmp |= (input[11] - base) << 6;
  tmp |= (input[12] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) >> (18 - 10);
  tmp |= (input[13] - base) << 10;
  tmp |= (input[14] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[14] - base) >> (18 - 14);
  tmp |= (input[15] - base) << 14;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack18_16(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 262143);
  tmp = (in32_val >> 18);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (18 - 4);
  output[1] = base + tmp;
  output[2] = base + ((in32_val >> 4) & 262143);
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (18 - 8);
  output[3] = base + tmp;
  output[4] = base + ((in32_val >> 8) & 262143);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (18 - 12);
  output[5] = base + tmp;
  output[6] = base + ((in32_val >> 12) & 262143);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (18 - 16);
  output[7] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (18 - 2);
  output[8] = base + tmp;
  output[9] = base + ((in32_val >> 2) & 262143);
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (18 - 6);
  output[10] = base + tmp;
  output[11] = base + ((in32_val >> 6) & 262143);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1023) << (18 - 10);
  output[12] = base + tmp;
  output[13] = base + ((in32_val >> 10) & 262143);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16383) << (18 - 14);
  output[14] = base + tmp;
  output[15] = base + ((in32_val >> 14) & 262143);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack19_16(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 19;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (19 - 6);
  tmp |= (input[2] - base) << 6;
  tmp |= (input[3] - base) << 25;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (19 - 12);
  tmp |= (input[4] - base) << 12;
  tmp |= (input[5] - base) << 31;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (19 - 18);
  tmp |= (input[6] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (19 - 5);
  tmp |= (input[7] - base) << 5;
  tmp |= (input[8] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) >> (19 - 11);
  tmp |= (input[9] - base) << 11;
  tmp |= (input[10] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[10] - base) >> (19 - 17);
  tmp |= (input[11] - base) << 17;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[11] - base) >> (19 - 4);
  tmp |= (input[12] - base) << 4;
  tmp |= (input[13] - base) << 23;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[13] - base) >> (19 - 10);
  tmp |= (input[14] - base) << 10;
  tmp |= (input[15] - base) << 29;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[15] - base) >> (19 - 16);
  /* remaining: 16 bits */
  output[offset..offset+2].copy_from_slice(&tmp.to_ne_bytes()[..2]);
  offset += 2;
  return offset as u32;
}
pub fn unpack19_16(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 524287);
  tmp = (in32_val >> 19);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (19 - 6);
  output[1] = base + tmp;
  output[2] = base + ((in32_val >> 6) & 524287);
  tmp = (in32_val >> 25);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (19 - 12);
  output[3] = base + tmp;
  output[4] = base + ((in32_val >> 12) & 524287);
  tmp = (in32_val >> 31);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 262143) << (19 - 18);
  output[5] = base + tmp;
  tmp = (in32_val >> 18);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 31) << (19 - 5);
  output[6] = base + tmp;
  output[7] = base + ((in32_val >> 5) & 524287);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 2047) << (19 - 11);
  output[8] = base + tmp;
  output[9] = base + ((in32_val >> 11) & 524287);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 131071) << (19 - 17);
  output[10] = base + tmp;
  tmp = (in32_val >> 17);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (19 - 4);
  output[11] = base + tmp;
  output[12] = base + ((in32_val >> 4) & 524287);
  tmp = (in32_val >> 23);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1023) << (19 - 10);
  output[13] = base + tmp;
  output[14] = base + ((in32_val >> 10) & 524287);
  tmp = (in32_val >> 29);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (19 - 16);
  output[15] = base + tmp;
  let consumed = offset - 2;
  return consumed as u32;
}
pub fn pack20_16(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (20 - 8);
  tmp |= (input[2] - base) << 8;
  tmp |= (input[3] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (20 - 16);
  tmp |= (input[4] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (20 - 4);
  tmp |= (input[5] - base) << 4;
  tmp |= (input[6] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (20 - 12);
  tmp |= (input[7] - base) << 12;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) << 0;
  tmp |= (input[9] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[9] - base) >> (20 - 8);
  tmp |= (input[10] - base) << 8;
  tmp |= (input[11] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[11] - base) >> (20 - 16);
  tmp |= (input[12] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) >> (20 - 4);
  tmp |= (input[13] - base) << 4;
  tmp |= (input[14] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[14] - base) >> (20 - 12);
  tmp |= (input[15] - base) << 12;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack20_16(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 1048575);
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (20 - 8);
  output[1] = base + tmp;
  output[2] = base + ((in32_val >> 8) & 1048575);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (20 - 16);
  output[3] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (20 - 4);
  output[4] = base + tmp;
  output[5] = base + ((in32_val >> 4) & 1048575);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (20 - 12);
  output[6] = base + tmp;
  output[7] = base + ((in32_val >> 12) & 1048575);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[8] = base + ((in32_val >> 0) & 1048575);
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (20 - 8);
  output[9] = base + tmp;
  output[10] = base + ((in32_val >> 8) & 1048575);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (20 - 16);
  output[11] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (20 - 4);
  output[12] = base + tmp;
  output[13] = base + ((in32_val >> 4) & 1048575);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (20 - 12);
  output[14] = base + tmp;
  output[15] = base + ((in32_val >> 12) & 1048575);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack21_16(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 21;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (21 - 10);
  tmp |= (input[2] - base) << 10;
  tmp |= (input[3] - base) << 31;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (21 - 20);
  tmp |= (input[4] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (21 - 9);
  tmp |= (input[5] - base) << 9;
  tmp |= (input[6] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (21 - 19);
  tmp |= (input[7] - base) << 19;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (21 - 8);
  tmp |= (input[8] - base) << 8;
  tmp |= (input[9] - base) << 29;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[9] - base) >> (21 - 18);
  tmp |= (input[10] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[10] - base) >> (21 - 7);
  tmp |= (input[11] - base) << 7;
  tmp |= (input[12] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) >> (21 - 17);
  tmp |= (input[13] - base) << 17;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[13] - base) >> (21 - 6);
  tmp |= (input[14] - base) << 6;
  tmp |= (input[15] - base) << 27;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[15] - base) >> (21 - 16);
  /* remaining: 16 bits */
  output[offset..offset+2].copy_from_slice(&tmp.to_ne_bytes()[..2]);
  offset += 2;
  return offset as u32;
}
pub fn unpack21_16(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 2097151);
  tmp = (in32_val >> 21);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1023) << (21 - 10);
  output[1] = base + tmp;
  output[2] = base + ((in32_val >> 10) & 2097151);
  tmp = (in32_val >> 31);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1048575) << (21 - 20);
  output[3] = base + tmp;
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 511) << (21 - 9);
  output[4] = base + tmp;
  output[5] = base + ((in32_val >> 9) & 2097151);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 524287) << (21 - 19);
  output[6] = base + tmp;
  tmp = (in32_val >> 19);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (21 - 8);
  output[7] = base + tmp;
  output[8] = base + ((in32_val >> 8) & 2097151);
  tmp = (in32_val >> 29);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 262143) << (21 - 18);
  output[9] = base + tmp;
  tmp = (in32_val >> 18);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 127) << (21 - 7);
  output[10] = base + tmp;
  output[11] = base + ((in32_val >> 7) & 2097151);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 131071) << (21 - 17);
  output[12] = base + tmp;
  tmp = (in32_val >> 17);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (21 - 6);
  output[13] = base + tmp;
  output[14] = base + ((in32_val >> 6) & 2097151);
  tmp = (in32_val >> 27);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (21 - 16);
  output[15] = base + tmp;
  let consumed = offset - 2;
  return consumed as u32;
}
pub fn pack22_16(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (22 - 12);
  tmp |= (input[2] - base) << 12;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (22 - 2);
  tmp |= (input[3] - base) << 2;
  tmp |= (input[4] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (22 - 14);
  tmp |= (input[5] - base) << 14;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (22 - 4);
  tmp |= (input[6] - base) << 4;
  tmp |= (input[7] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (22 - 16);
  tmp |= (input[8] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) >> (22 - 6);
  tmp |= (input[9] - base) << 6;
  tmp |= (input[10] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[10] - base) >> (22 - 18);
  tmp |= (input[11] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[11] - base) >> (22 - 8);
  tmp |= (input[12] - base) << 8;
  tmp |= (input[13] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[13] - base) >> (22 - 20);
  tmp |= (input[14] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[14] - base) >> (22 - 10);
  tmp |= (input[15] - base) << 10;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack22_16(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 4194303);
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (22 - 12);
  output[1] = base + tmp;
  tmp = (in32_val >> 12);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (22 - 2);
  output[2] = base + tmp;
  output[3] = base + ((in32_val >> 2) & 4194303);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16383) << (22 - 14);
  output[4] = base + tmp;
  tmp = (in32_val >> 14);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (22 - 4);
  output[5] = base + tmp;
  output[6] = base + ((in32_val >> 4) & 4194303);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (22 - 16);
  output[7] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (22 - 6);
  output[8] = base + tmp;
  output[9] = base + ((in32_val >> 6) & 4194303);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 262143) << (22 - 18);
  output[10] = base + tmp;
  tmp = (in32_val >> 18);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (22 - 8);
  output[11] = base + tmp;
  output[12] = base + ((in32_val >> 8) & 4194303);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1048575) << (22 - 20);
  output[13] = base + tmp;
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1023) << (22 - 10);
  output[14] = base + tmp;
  output[15] = base + ((in32_val >> 10) & 4194303);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack23_16(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 23;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (23 - 14);
  tmp |= (input[2] - base) << 14;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (23 - 5);
  tmp |= (input[3] - base) << 5;
  tmp |= (input[4] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (23 - 19);
  tmp |= (input[5] - base) << 19;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (23 - 10);
  tmp |= (input[6] - base) << 10;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (23 - 1);
  tmp |= (input[7] - base) << 1;
  tmp |= (input[8] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) >> (23 - 15);
  tmp |= (input[9] - base) << 15;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[9] - base) >> (23 - 6);
  tmp |= (input[10] - base) << 6;
  tmp |= (input[11] - base) << 29;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[11] - base) >> (23 - 20);
  tmp |= (input[12] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) >> (23 - 11);
  tmp |= (input[13] - base) << 11;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[13] - base) >> (23 - 2);
  tmp |= (input[14] - base) << 2;
  tmp |= (input[15] - base) << 25;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[15] - base) >> (23 - 16);
  /* remaining: 16 bits */
  output[offset..offset+2].copy_from_slice(&tmp.to_ne_bytes()[..2]);
  offset += 2;
  return offset as u32;
}
pub fn unpack23_16(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 8388607);
  tmp = (in32_val >> 23);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16383) << (23 - 14);
  output[1] = base + tmp;
  tmp = (in32_val >> 14);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 31) << (23 - 5);
  output[2] = base + tmp;
  output[3] = base + ((in32_val >> 5) & 8388607);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 524287) << (23 - 19);
  output[4] = base + tmp;
  tmp = (in32_val >> 19);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1023) << (23 - 10);
  output[5] = base + tmp;
  tmp = (in32_val >> 10);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1) << (23 - 1);
  output[6] = base + tmp;
  output[7] = base + ((in32_val >> 1) & 8388607);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 32767) << (23 - 15);
  output[8] = base + tmp;
  tmp = (in32_val >> 15);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (23 - 6);
  output[9] = base + tmp;
  output[10] = base + ((in32_val >> 6) & 8388607);
  tmp = (in32_val >> 29);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1048575) << (23 - 20);
  output[11] = base + tmp;
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 2047) << (23 - 11);
  output[12] = base + tmp;
  tmp = (in32_val >> 11);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (23 - 2);
  output[13] = base + tmp;
  output[14] = base + ((in32_val >> 2) & 8388607);
  tmp = (in32_val >> 25);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (23 - 16);
  output[15] = base + tmp;
  let consumed = offset - 2;
  return consumed as u32;
}
pub fn pack24_16(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (24 - 16);
  tmp |= (input[2] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (24 - 8);
  tmp |= (input[3] - base) << 8;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) << 0;
  tmp |= (input[5] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (24 - 16);
  tmp |= (input[6] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (24 - 8);
  tmp |= (input[7] - base) << 8;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) << 0;
  tmp |= (input[9] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[9] - base) >> (24 - 16);
  tmp |= (input[10] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[10] - base) >> (24 - 8);
  tmp |= (input[11] - base) << 8;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) << 0;
  tmp |= (input[13] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[13] - base) >> (24 - 16);
  tmp |= (input[14] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[14] - base) >> (24 - 8);
  tmp |= (input[15] - base) << 8;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack24_16(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 16777215);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (24 - 16);
  output[1] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (24 - 8);
  output[2] = base + tmp;
  output[3] = base + ((in32_val >> 8) & 16777215);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[4] = base + ((in32_val >> 0) & 16777215);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (24 - 16);
  output[5] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (24 - 8);
  output[6] = base + tmp;
  output[7] = base + ((in32_val >> 8) & 16777215);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[8] = base + ((in32_val >> 0) & 16777215);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (24 - 16);
  output[9] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (24 - 8);
  output[10] = base + tmp;
  output[11] = base + ((in32_val >> 8) & 16777215);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[12] = base + ((in32_val >> 0) & 16777215);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (24 - 16);
  output[13] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (24 - 8);
  output[14] = base + tmp;
  output[15] = base + ((in32_val >> 8) & 16777215);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack25_16(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 25;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (25 - 18);
  tmp |= (input[2] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (25 - 11);
  tmp |= (input[3] - base) << 11;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (25 - 4);
  tmp |= (input[4] - base) << 4;
  tmp |= (input[5] - base) << 29;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (25 - 22);
  tmp |= (input[6] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (25 - 15);
  tmp |= (input[7] - base) << 15;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (25 - 8);
  tmp |= (input[8] - base) << 8;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) >> (25 - 1);
  tmp |= (input[9] - base) << 1;
  tmp |= (input[10] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[10] - base) >> (25 - 19);
  tmp |= (input[11] - base) << 19;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[11] - base) >> (25 - 12);
  tmp |= (input[12] - base) << 12;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) >> (25 - 5);
  tmp |= (input[13] - base) << 5;
  tmp |= (input[14] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[14] - base) >> (25 - 23);
  tmp |= (input[15] - base) << 23;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[15] - base) >> (25 - 16);
  /* remaining: 16 bits */
  output[offset..offset+2].copy_from_slice(&tmp.to_ne_bytes()[..2]);
  offset += 2;
  return offset as u32;
}
pub fn unpack25_16(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 33554431);
  tmp = (in32_val >> 25);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 262143) << (25 - 18);
  output[1] = base + tmp;
  tmp = (in32_val >> 18);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 2047) << (25 - 11);
  output[2] = base + tmp;
  tmp = (in32_val >> 11);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (25 - 4);
  output[3] = base + tmp;
  output[4] = base + ((in32_val >> 4) & 33554431);
  tmp = (in32_val >> 29);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4194303) << (25 - 22);
  output[5] = base + tmp;
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 32767) << (25 - 15);
  output[6] = base + tmp;
  tmp = (in32_val >> 15);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (25 - 8);
  output[7] = base + tmp;
  tmp = (in32_val >> 8);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1) << (25 - 1);
  output[8] = base + tmp;
  output[9] = base + ((in32_val >> 1) & 33554431);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 524287) << (25 - 19);
  output[10] = base + tmp;
  tmp = (in32_val >> 19);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (25 - 12);
  output[11] = base + tmp;
  tmp = (in32_val >> 12);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 31) << (25 - 5);
  output[12] = base + tmp;
  output[13] = base + ((in32_val >> 5) & 33554431);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 8388607) << (25 - 23);
  output[14] = base + tmp;
  tmp = (in32_val >> 23);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (25 - 16);
  output[15] = base + tmp;
  let consumed = offset - 2;
  return consumed as u32;
}
pub fn pack26_16(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (26 - 20);
  tmp |= (input[2] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (26 - 14);
  tmp |= (input[3] - base) << 14;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (26 - 8);
  tmp |= (input[4] - base) << 8;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (26 - 2);
  tmp |= (input[5] - base) << 2;
  tmp |= (input[6] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (26 - 22);
  tmp |= (input[7] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (26 - 16);
  tmp |= (input[8] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) >> (26 - 10);
  tmp |= (input[9] - base) << 10;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[9] - base) >> (26 - 4);
  tmp |= (input[10] - base) << 4;
  tmp |= (input[11] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[11] - base) >> (26 - 24);
  tmp |= (input[12] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) >> (26 - 18);
  tmp |= (input[13] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[13] - base) >> (26 - 12);
  tmp |= (input[14] - base) << 12;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[14] - base) >> (26 - 6);
  tmp |= (input[15] - base) << 6;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack26_16(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 67108863);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1048575) << (26 - 20);
  output[1] = base + tmp;
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16383) << (26 - 14);
  output[2] = base + tmp;
  tmp = (in32_val >> 14);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (26 - 8);
  output[3] = base + tmp;
  tmp = (in32_val >> 8);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (26 - 2);
  output[4] = base + tmp;
  output[5] = base + ((in32_val >> 2) & 67108863);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4194303) << (26 - 22);
  output[6] = base + tmp;
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (26 - 16);
  output[7] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1023) << (26 - 10);
  output[8] = base + tmp;
  tmp = (in32_val >> 10);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (26 - 4);
  output[9] = base + tmp;
  output[10] = base + ((in32_val >> 4) & 67108863);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16777215) << (26 - 24);
  output[11] = base + tmp;
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 262143) << (26 - 18);
  output[12] = base + tmp;
  tmp = (in32_val >> 18);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (26 - 12);
  output[13] = base + tmp;
  tmp = (in32_val >> 12);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (26 - 6);
  output[14] = base + tmp;
  output[15] = base + ((in32_val >> 6) & 67108863);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack27_16(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 27;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (27 - 22);
  tmp |= (input[2] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (27 - 17);
  tmp |= (input[3] - base) << 17;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (27 - 12);
  tmp |= (input[4] - base) << 12;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (27 - 7);
  tmp |= (input[5] - base) << 7;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (27 - 2);
  tmp |= (input[6] - base) << 2;
  tmp |= (input[7] - base) << 29;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (27 - 24);
  tmp |= (input[8] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) >> (27 - 19);
  tmp |= (input[9] - base) << 19;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[9] - base) >> (27 - 14);
  tmp |= (input[10] - base) << 14;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[10] - base) >> (27 - 9);
  tmp |= (input[11] - base) << 9;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[11] - base) >> (27 - 4);
  tmp |= (input[12] - base) << 4;
  tmp |= (input[13] - base) << 31;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[13] - base) >> (27 - 26);
  tmp |= (input[14] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[14] - base) >> (27 - 21);
  tmp |= (input[15] - base) << 21;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[15] - base) >> (27 - 16);
  /* remaining: 16 bits */
  output[offset..offset+2].copy_from_slice(&tmp.to_ne_bytes()[..2]);
  offset += 2;
  return offset as u32;
}
pub fn unpack27_16(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 134217727);
  tmp = (in32_val >> 27);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4194303) << (27 - 22);
  output[1] = base + tmp;
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 131071) << (27 - 17);
  output[2] = base + tmp;
  tmp = (in32_val >> 17);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (27 - 12);
  output[3] = base + tmp;
  tmp = (in32_val >> 12);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 127) << (27 - 7);
  output[4] = base + tmp;
  tmp = (in32_val >> 7);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (27 - 2);
  output[5] = base + tmp;
  output[6] = base + ((in32_val >> 2) & 134217727);
  tmp = (in32_val >> 29);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16777215) << (27 - 24);
  output[7] = base + tmp;
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 524287) << (27 - 19);
  output[8] = base + tmp;
  tmp = (in32_val >> 19);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16383) << (27 - 14);
  output[9] = base + tmp;
  tmp = (in32_val >> 14);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 511) << (27 - 9);
  output[10] = base + tmp;
  tmp = (in32_val >> 9);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (27 - 4);
  output[11] = base + tmp;
  output[12] = base + ((in32_val >> 4) & 134217727);
  tmp = (in32_val >> 31);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 67108863) << (27 - 26);
  output[13] = base + tmp;
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 2097151) << (27 - 21);
  output[14] = base + tmp;
  tmp = (in32_val >> 21);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (27 - 16);
  output[15] = base + tmp;
  let consumed = offset - 2;
  return consumed as u32;
}
pub fn pack28_16(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (28 - 24);
  tmp |= (input[2] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (28 - 20);
  tmp |= (input[3] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (28 - 16);
  tmp |= (input[4] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (28 - 12);
  tmp |= (input[5] - base) << 12;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (28 - 8);
  tmp |= (input[6] - base) << 8;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (28 - 4);
  tmp |= (input[7] - base) << 4;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) << 0;
  tmp |= (input[9] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[9] - base) >> (28 - 24);
  tmp |= (input[10] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[10] - base) >> (28 - 20);
  tmp |= (input[11] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[11] - base) >> (28 - 16);
  tmp |= (input[12] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) >> (28 - 12);
  tmp |= (input[13] - base) << 12;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[13] - base) >> (28 - 8);
  tmp |= (input[14] - base) << 8;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[14] - base) >> (28 - 4);
  tmp |= (input[15] - base) << 4;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack28_16(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 268435455);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16777215) << (28 - 24);
  output[1] = base + tmp;
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1048575) << (28 - 20);
  output[2] = base + tmp;
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (28 - 16);
  output[3] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (28 - 12);
  output[4] = base + tmp;
  tmp = (in32_val >> 12);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (28 - 8);
  output[5] = base + tmp;
  tmp = (in32_val >> 8);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (28 - 4);
  output[6] = base + tmp;
  output[7] = base + ((in32_val >> 4) & 268435455);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[8] = base + ((in32_val >> 0) & 268435455);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16777215) << (28 - 24);
  output[9] = base + tmp;
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1048575) << (28 - 20);
  output[10] = base + tmp;
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (28 - 16);
  output[11] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (28 - 12);
  output[12] = base + tmp;
  tmp = (in32_val >> 12);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (28 - 8);
  output[13] = base + tmp;
  tmp = (in32_val >> 8);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (28 - 4);
  output[14] = base + tmp;
  output[15] = base + ((in32_val >> 4) & 268435455);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack29_16(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 29;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (29 - 26);
  tmp |= (input[2] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (29 - 23);
  tmp |= (input[3] - base) << 23;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (29 - 20);
  tmp |= (input[4] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (29 - 17);
  tmp |= (input[5] - base) << 17;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (29 - 14);
  tmp |= (input[6] - base) << 14;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (29 - 11);
  tmp |= (input[7] - base) << 11;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (29 - 8);
  tmp |= (input[8] - base) << 8;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) >> (29 - 5);
  tmp |= (input[9] - base) << 5;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[9] - base) >> (29 - 2);
  tmp |= (input[10] - base) << 2;
  tmp |= (input[11] - base) << 31;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[11] - base) >> (29 - 28);
  tmp |= (input[12] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) >> (29 - 25);
  tmp |= (input[13] - base) << 25;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[13] - base) >> (29 - 22);
  tmp |= (input[14] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[14] - base) >> (29 - 19);
  tmp |= (input[15] - base) << 19;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[15] - base) >> (29 - 16);
  /* remaining: 16 bits */
  output[offset..offset+2].copy_from_slice(&tmp.to_ne_bytes()[..2]);
  offset += 2;
  return offset as u32;
}
pub fn unpack29_16(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 536870911);
  tmp = (in32_val >> 29);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 67108863) << (29 - 26);
  output[1] = base + tmp;
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 8388607) << (29 - 23);
  output[2] = base + tmp;
  tmp = (in32_val >> 23);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1048575) << (29 - 20);
  output[3] = base + tmp;
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 131071) << (29 - 17);
  output[4] = base + tmp;
  tmp = (in32_val >> 17);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16383) << (29 - 14);
  output[5] = base + tmp;
  tmp = (in32_val >> 14);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 2047) << (29 - 11);
  output[6] = base + tmp;
  tmp = (in32_val >> 11);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (29 - 8);
  output[7] = base + tmp;
  tmp = (in32_val >> 8);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 31) << (29 - 5);
  output[8] = base + tmp;
  tmp = (in32_val >> 5);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (29 - 2);
  output[9] = base + tmp;
  output[10] = base + ((in32_val >> 2) & 536870911);
  tmp = (in32_val >> 31);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 268435455) << (29 - 28);
  output[11] = base + tmp;
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 33554431) << (29 - 25);
  output[12] = base + tmp;
  tmp = (in32_val >> 25);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4194303) << (29 - 22);
  output[13] = base + tmp;
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 524287) << (29 - 19);
  output[14] = base + tmp;
  tmp = (in32_val >> 19);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (29 - 16);
  output[15] = base + tmp;
  let consumed = offset - 2;
  return consumed as u32;
}
pub fn pack30_16(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (30 - 28);
  tmp |= (input[2] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (30 - 26);
  tmp |= (input[3] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (30 - 24);
  tmp |= (input[4] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (30 - 22);
  tmp |= (input[5] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (30 - 20);
  tmp |= (input[6] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (30 - 18);
  tmp |= (input[7] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (30 - 16);
  tmp |= (input[8] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) >> (30 - 14);
  tmp |= (input[9] - base) << 14;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[9] - base) >> (30 - 12);
  tmp |= (input[10] - base) << 12;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[10] - base) >> (30 - 10);
  tmp |= (input[11] - base) << 10;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[11] - base) >> (30 - 8);
  tmp |= (input[12] - base) << 8;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) >> (30 - 6);
  tmp |= (input[13] - base) << 6;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[13] - base) >> (30 - 4);
  tmp |= (input[14] - base) << 4;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[14] - base) >> (30 - 2);
  tmp |= (input[15] - base) << 2;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack30_16(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 1073741823);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 268435455) << (30 - 28);
  output[1] = base + tmp;
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 67108863) << (30 - 26);
  output[2] = base + tmp;
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16777215) << (30 - 24);
  output[3] = base + tmp;
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4194303) << (30 - 22);
  output[4] = base + tmp;
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1048575) << (30 - 20);
  output[5] = base + tmp;
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 262143) << (30 - 18);
  output[6] = base + tmp;
  tmp = (in32_val >> 18);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (30 - 16);
  output[7] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16383) << (30 - 14);
  output[8] = base + tmp;
  tmp = (in32_val >> 14);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (30 - 12);
  output[9] = base + tmp;
  tmp = (in32_val >> 12);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1023) << (30 - 10);
  output[10] = base + tmp;
  tmp = (in32_val >> 10);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (30 - 8);
  output[11] = base + tmp;
  tmp = (in32_val >> 8);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (30 - 6);
  output[12] = base + tmp;
  tmp = (in32_val >> 6);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (30 - 4);
  output[13] = base + tmp;
  tmp = (in32_val >> 4);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (30 - 2);
  output[14] = base + tmp;
  output[15] = base + ((in32_val >> 2) & 1073741823);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack31_16(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 31;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (31 - 30);
  tmp |= (input[2] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (31 - 29);
  tmp |= (input[3] - base) << 29;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (31 - 28);
  tmp |= (input[4] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (31 - 27);
  tmp |= (input[5] - base) << 27;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (31 - 26);
  tmp |= (input[6] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (31 - 25);
  tmp |= (input[7] - base) << 25;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (31 - 24);
  tmp |= (input[8] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[8] - base) >> (31 - 23);
  tmp |= (input[9] - base) << 23;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[9] - base) >> (31 - 22);
  tmp |= (input[10] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[10] - base) >> (31 - 21);
  tmp |= (input[11] - base) << 21;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[11] - base) >> (31 - 20);
  tmp |= (input[12] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[12] - base) >> (31 - 19);
  tmp |= (input[13] - base) << 19;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[13] - base) >> (31 - 18);
  tmp |= (input[14] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[14] - base) >> (31 - 17);
  tmp |= (input[15] - base) << 17;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[15] - base) >> (31 - 16);
  /* remaining: 16 bits */
  output[offset..offset+2].copy_from_slice(&tmp.to_ne_bytes()[..2]);
  offset += 2;
  return offset as u32;
}
pub fn unpack31_16(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 2147483647);
  tmp = (in32_val >> 31);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1073741823) << (31 - 30);
  output[1] = base + tmp;
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 536870911) << (31 - 29);
  output[2] = base + tmp;
  tmp = (in32_val >> 29);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 268435455) << (31 - 28);
  output[3] = base + tmp;
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 134217727) << (31 - 27);
  output[4] = base + tmp;
  tmp = (in32_val >> 27);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 67108863) << (31 - 26);
  output[5] = base + tmp;
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 33554431) << (31 - 25);
  output[6] = base + tmp;
  tmp = (in32_val >> 25);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16777215) << (31 - 24);
  output[7] = base + tmp;
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 8388607) << (31 - 23);
  output[8] = base + tmp;
  tmp = (in32_val >> 23);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4194303) << (31 - 22);
  output[9] = base + tmp;
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 2097151) << (31 - 21);
  output[10] = base + tmp;
  tmp = (in32_val >> 21);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1048575) << (31 - 20);
  output[11] = base + tmp;
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 524287) << (31 - 19);
  output[12] = base + tmp;
  tmp = (in32_val >> 19);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 262143) << (31 - 18);
  output[13] = base + tmp;
  tmp = (in32_val >> 18);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 131071) << (31 - 17);
  output[14] = base + tmp;
  tmp = (in32_val >> 17);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (31 - 16);
  output[15] = base + tmp;
  let consumed = offset - 2;
  return consumed as u32;
}
pub fn pack32_16(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  for i in 0..16 {
    let val = input[i] - base;
    output[i*4..(i+1)*4].copy_from_slice(&val.to_ne_bytes());
  }
  return 16 * 4;
}
pub fn unpack32_16(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  for i in 0..16 {
    let val = u32::from_ne_bytes(input[i*4..(i+1)*4].try_into().unwrap());
    output[i] = base + val;
  }
  return 16 * 4;
}
pub fn pack1_8(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 1;
  tmp |= (input[2] - base) << 2;
  tmp |= (input[3] - base) << 3;
  tmp |= (input[4] - base) << 4;
  tmp |= (input[5] - base) << 5;
  tmp |= (input[6] - base) << 6;
  tmp |= (input[7] - base) << 7;
  /* remaining: 24 bits */
  output[offset..offset+1].copy_from_slice(&tmp.to_ne_bytes()[..1]);
  offset += 1;
  return offset as u32;
}
pub fn unpack1_8(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 1);
  output[1] = base + ((in32_val >> 1) & 1);
  output[2] = base + ((in32_val >> 2) & 1);
  output[3] = base + ((in32_val >> 3) & 1);
  output[4] = base + ((in32_val >> 4) & 1);
  output[5] = base + ((in32_val >> 5) & 1);
  output[6] = base + ((in32_val >> 6) & 1);
  output[7] = base + ((in32_val >> 7) & 1);
  let consumed = offset - 3;
  return consumed as u32;
}
pub fn pack2_8(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 2;
  tmp |= (input[2] - base) << 4;
  tmp |= (input[3] - base) << 6;
  tmp |= (input[4] - base) << 8;
  tmp |= (input[5] - base) << 10;
  tmp |= (input[6] - base) << 12;
  tmp |= (input[7] - base) << 14;
  /* remaining: 16 bits */
  output[offset..offset+2].copy_from_slice(&tmp.to_ne_bytes()[..2]);
  offset += 2;
  return offset as u32;
}
pub fn unpack2_8(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 3);
  output[1] = base + ((in32_val >> 2) & 3);
  output[2] = base + ((in32_val >> 4) & 3);
  output[3] = base + ((in32_val >> 6) & 3);
  output[4] = base + ((in32_val >> 8) & 3);
  output[5] = base + ((in32_val >> 10) & 3);
  output[6] = base + ((in32_val >> 12) & 3);
  output[7] = base + ((in32_val >> 14) & 3);
  let consumed = offset - 2;
  return consumed as u32;
}
pub fn pack3_8(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 3;
  tmp |= (input[2] - base) << 6;
  tmp |= (input[3] - base) << 9;
  tmp |= (input[4] - base) << 12;
  tmp |= (input[5] - base) << 15;
  tmp |= (input[6] - base) << 18;
  tmp |= (input[7] - base) << 21;
  /* remaining: 8 bits */
  output[offset..offset+3].copy_from_slice(&tmp.to_ne_bytes()[..3]);
  offset += 3;
  return offset as u32;
}
pub fn unpack3_8(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 7);
  output[1] = base + ((in32_val >> 3) & 7);
  output[2] = base + ((in32_val >> 6) & 7);
  output[3] = base + ((in32_val >> 9) & 7);
  output[4] = base + ((in32_val >> 12) & 7);
  output[5] = base + ((in32_val >> 15) & 7);
  output[6] = base + ((in32_val >> 18) & 7);
  output[7] = base + ((in32_val >> 21) & 7);
  let consumed = offset - 1;
  return consumed as u32;
}
pub fn pack4_8(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 4;
  tmp |= (input[2] - base) << 8;
  tmp |= (input[3] - base) << 12;
  tmp |= (input[4] - base) << 16;
  tmp |= (input[5] - base) << 20;
  tmp |= (input[6] - base) << 24;
  tmp |= (input[7] - base) << 28;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack4_8(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 15);
  output[1] = base + ((in32_val >> 4) & 15);
  output[2] = base + ((in32_val >> 8) & 15);
  output[3] = base + ((in32_val >> 12) & 15);
  output[4] = base + ((in32_val >> 16) & 15);
  output[5] = base + ((in32_val >> 20) & 15);
  output[6] = base + ((in32_val >> 24) & 15);
  output[7] = base + ((in32_val >> 28) & 15);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack5_8(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 5;
  tmp |= (input[2] - base) << 10;
  tmp |= (input[3] - base) << 15;
  tmp |= (input[4] - base) << 20;
  tmp |= (input[5] - base) << 25;
  tmp |= (input[6] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (5 - 3);
  tmp |= (input[7] - base) << 3;
  /* remaining: 24 bits */
  output[offset..offset+1].copy_from_slice(&tmp.to_ne_bytes()[..1]);
  offset += 1;
  return offset as u32;
}
pub fn unpack5_8(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 31);
  output[1] = base + ((in32_val >> 5) & 31);
  output[2] = base + ((in32_val >> 10) & 31);
  output[3] = base + ((in32_val >> 15) & 31);
  output[4] = base + ((in32_val >> 20) & 31);
  output[5] = base + ((in32_val >> 25) & 31);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 7) << (5 - 3);
  output[6] = base + tmp;
  output[7] = base + ((in32_val >> 3) & 31);
  let consumed = offset - 3;
  return consumed as u32;
}
pub fn pack6_8(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 6;
  tmp |= (input[2] - base) << 12;
  tmp |= (input[3] - base) << 18;
  tmp |= (input[4] - base) << 24;
  tmp |= (input[5] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (6 - 4);
  tmp |= (input[6] - base) << 4;
  tmp |= (input[7] - base) << 10;
  /* remaining: 16 bits */
  output[offset..offset+2].copy_from_slice(&tmp.to_ne_bytes()[..2]);
  offset += 2;
  return offset as u32;
}
pub fn unpack6_8(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 63);
  output[1] = base + ((in32_val >> 6) & 63);
  output[2] = base + ((in32_val >> 12) & 63);
  output[3] = base + ((in32_val >> 18) & 63);
  output[4] = base + ((in32_val >> 24) & 63);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (6 - 4);
  output[5] = base + tmp;
  output[6] = base + ((in32_val >> 4) & 63);
  output[7] = base + ((in32_val >> 10) & 63);
  let consumed = offset - 2;
  return consumed as u32;
}
pub fn pack7_8(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 7;
  tmp |= (input[2] - base) << 14;
  tmp |= (input[3] - base) << 21;
  tmp |= (input[4] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (7 - 3);
  tmp |= (input[5] - base) << 3;
  tmp |= (input[6] - base) << 10;
  tmp |= (input[7] - base) << 17;
  /* remaining: 8 bits */
  output[offset..offset+3].copy_from_slice(&tmp.to_ne_bytes()[..3]);
  offset += 3;
  return offset as u32;
}
pub fn unpack7_8(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 127);
  output[1] = base + ((in32_val >> 7) & 127);
  output[2] = base + ((in32_val >> 14) & 127);
  output[3] = base + ((in32_val >> 21) & 127);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 7) << (7 - 3);
  output[4] = base + tmp;
  output[5] = base + ((in32_val >> 3) & 127);
  output[6] = base + ((in32_val >> 10) & 127);
  output[7] = base + ((in32_val >> 17) & 127);
  let consumed = offset - 1;
  return consumed as u32;
}
pub fn pack8_8(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 8;
  tmp |= (input[2] - base) << 16;
  tmp |= (input[3] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) << 0;
  tmp |= (input[5] - base) << 8;
  tmp |= (input[6] - base) << 16;
  tmp |= (input[7] - base) << 24;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack8_8(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 255);
  output[1] = base + ((in32_val >> 8) & 255);
  output[2] = base + ((in32_val >> 16) & 255);
  output[3] = base + ((in32_val >> 24) & 255);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[4] = base + ((in32_val >> 0) & 255);
  output[5] = base + ((in32_val >> 8) & 255);
  output[6] = base + ((in32_val >> 16) & 255);
  output[7] = base + ((in32_val >> 24) & 255);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack9_8(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 9;
  tmp |= (input[2] - base) << 18;
  tmp |= (input[3] - base) << 27;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (9 - 4);
  tmp |= (input[4] - base) << 4;
  tmp |= (input[5] - base) << 13;
  tmp |= (input[6] - base) << 22;
  tmp |= (input[7] - base) << 31;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (9 - 8);
  /* remaining: 24 bits */
  output[offset..offset+1].copy_from_slice(&tmp.to_ne_bytes()[..1]);
  offset += 1;
  return offset as u32;
}
pub fn unpack9_8(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 511);
  output[1] = base + ((in32_val >> 9) & 511);
  output[2] = base + ((in32_val >> 18) & 511);
  tmp = (in32_val >> 27);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (9 - 4);
  output[3] = base + tmp;
  output[4] = base + ((in32_val >> 4) & 511);
  output[5] = base + ((in32_val >> 13) & 511);
  output[6] = base + ((in32_val >> 22) & 511);
  tmp = (in32_val >> 31);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (9 - 8);
  output[7] = base + tmp;
  let consumed = offset - 3;
  return consumed as u32;
}
pub fn pack10_8(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 10;
  tmp |= (input[2] - base) << 20;
  tmp |= (input[3] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (10 - 8);
  tmp |= (input[4] - base) << 8;
  tmp |= (input[5] - base) << 18;
  tmp |= (input[6] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (10 - 6);
  tmp |= (input[7] - base) << 6;
  /* remaining: 16 bits */
  output[offset..offset+2].copy_from_slice(&tmp.to_ne_bytes()[..2]);
  offset += 2;
  return offset as u32;
}
pub fn unpack10_8(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 1023);
  output[1] = base + ((in32_val >> 10) & 1023);
  output[2] = base + ((in32_val >> 20) & 1023);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (10 - 8);
  output[3] = base + tmp;
  output[4] = base + ((in32_val >> 8) & 1023);
  output[5] = base + ((in32_val >> 18) & 1023);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (10 - 6);
  output[6] = base + tmp;
  output[7] = base + ((in32_val >> 6) & 1023);
  let consumed = offset - 2;
  return consumed as u32;
}
pub fn pack11_8(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 11;
  tmp |= (input[2] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (11 - 1);
  tmp |= (input[3] - base) << 1;
  tmp |= (input[4] - base) << 12;
  tmp |= (input[5] - base) << 23;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (11 - 2);
  tmp |= (input[6] - base) << 2;
  tmp |= (input[7] - base) << 13;
  /* remaining: 8 bits */
  output[offset..offset+3].copy_from_slice(&tmp.to_ne_bytes()[..3]);
  offset += 3;
  return offset as u32;
}
pub fn unpack11_8(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 2047);
  output[1] = base + ((in32_val >> 11) & 2047);
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1) << (11 - 1);
  output[2] = base + tmp;
  output[3] = base + ((in32_val >> 1) & 2047);
  output[4] = base + ((in32_val >> 12) & 2047);
  tmp = (in32_val >> 23);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (11 - 2);
  output[5] = base + tmp;
  output[6] = base + ((in32_val >> 2) & 2047);
  output[7] = base + ((in32_val >> 13) & 2047);
  let consumed = offset - 1;
  return consumed as u32;
}
pub fn pack12_8(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 12;
  tmp |= (input[2] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (12 - 4);
  tmp |= (input[3] - base) << 4;
  tmp |= (input[4] - base) << 16;
  tmp |= (input[5] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (12 - 8);
  tmp |= (input[6] - base) << 8;
  tmp |= (input[7] - base) << 20;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack12_8(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 4095);
  output[1] = base + ((in32_val >> 12) & 4095);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (12 - 4);
  output[2] = base + tmp;
  output[3] = base + ((in32_val >> 4) & 4095);
  output[4] = base + ((in32_val >> 16) & 4095);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (12 - 8);
  output[5] = base + tmp;
  output[6] = base + ((in32_val >> 8) & 4095);
  output[7] = base + ((in32_val >> 20) & 4095);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack13_8(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 13;
  tmp |= (input[2] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (13 - 7);
  tmp |= (input[3] - base) << 7;
  tmp |= (input[4] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (13 - 1);
  tmp |= (input[5] - base) << 1;
  tmp |= (input[6] - base) << 14;
  tmp |= (input[7] - base) << 27;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (13 - 8);
  /* remaining: 24 bits */
  output[offset..offset+1].copy_from_slice(&tmp.to_ne_bytes()[..1]);
  offset += 1;
  return offset as u32;
}
pub fn unpack13_8(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 8191);
  output[1] = base + ((in32_val >> 13) & 8191);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 127) << (13 - 7);
  output[2] = base + tmp;
  output[3] = base + ((in32_val >> 7) & 8191);
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1) << (13 - 1);
  output[4] = base + tmp;
  output[5] = base + ((in32_val >> 1) & 8191);
  output[6] = base + ((in32_val >> 14) & 8191);
  tmp = (in32_val >> 27);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (13 - 8);
  output[7] = base + tmp;
  let consumed = offset - 3;
  return consumed as u32;
}
pub fn pack14_8(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 14;
  tmp |= (input[2] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (14 - 10);
  tmp |= (input[3] - base) << 10;
  tmp |= (input[4] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (14 - 6);
  tmp |= (input[5] - base) << 6;
  tmp |= (input[6] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (14 - 2);
  tmp |= (input[7] - base) << 2;
  /* remaining: 16 bits */
  output[offset..offset+2].copy_from_slice(&tmp.to_ne_bytes()[..2]);
  offset += 2;
  return offset as u32;
}
pub fn unpack14_8(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 16383);
  output[1] = base + ((in32_val >> 14) & 16383);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1023) << (14 - 10);
  output[2] = base + tmp;
  output[3] = base + ((in32_val >> 10) & 16383);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (14 - 6);
  output[4] = base + tmp;
  output[5] = base + ((in32_val >> 6) & 16383);
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (14 - 2);
  output[6] = base + tmp;
  output[7] = base + ((in32_val >> 2) & 16383);
  let consumed = offset - 2;
  return consumed as u32;
}
pub fn pack15_8(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 15;
  tmp |= (input[2] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (15 - 13);
  tmp |= (input[3] - base) << 13;
  tmp |= (input[4] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (15 - 11);
  tmp |= (input[5] - base) << 11;
  tmp |= (input[6] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (15 - 9);
  tmp |= (input[7] - base) << 9;
  /* remaining: 8 bits */
  output[offset..offset+3].copy_from_slice(&tmp.to_ne_bytes()[..3]);
  offset += 3;
  return offset as u32;
}
pub fn unpack15_8(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 32767);
  output[1] = base + ((in32_val >> 15) & 32767);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 8191) << (15 - 13);
  output[2] = base + tmp;
  output[3] = base + ((in32_val >> 13) & 32767);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 2047) << (15 - 11);
  output[4] = base + tmp;
  output[5] = base + ((in32_val >> 11) & 32767);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 511) << (15 - 9);
  output[6] = base + tmp;
  output[7] = base + ((in32_val >> 9) & 32767);
  let consumed = offset - 1;
  return consumed as u32;
}
pub fn pack16_8(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) << 0;
  tmp |= (input[3] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) << 0;
  tmp |= (input[5] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) << 0;
  tmp |= (input[7] - base) << 16;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack16_8(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 65535);
  output[1] = base + ((in32_val >> 16) & 65535);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[2] = base + ((in32_val >> 0) & 65535);
  output[3] = base + ((in32_val >> 16) & 65535);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[4] = base + ((in32_val >> 0) & 65535);
  output[5] = base + ((in32_val >> 16) & 65535);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[6] = base + ((in32_val >> 0) & 65535);
  output[7] = base + ((in32_val >> 16) & 65535);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack17_8(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 17;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (17 - 2);
  tmp |= (input[2] - base) << 2;
  tmp |= (input[3] - base) << 19;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (17 - 4);
  tmp |= (input[4] - base) << 4;
  tmp |= (input[5] - base) << 21;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (17 - 6);
  tmp |= (input[6] - base) << 6;
  tmp |= (input[7] - base) << 23;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (17 - 8);
  /* remaining: 24 bits */
  output[offset..offset+1].copy_from_slice(&tmp.to_ne_bytes()[..1]);
  offset += 1;
  return offset as u32;
}
pub fn unpack17_8(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 131071);
  tmp = (in32_val >> 17);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (17 - 2);
  output[1] = base + tmp;
  output[2] = base + ((in32_val >> 2) & 131071);
  tmp = (in32_val >> 19);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (17 - 4);
  output[3] = base + tmp;
  output[4] = base + ((in32_val >> 4) & 131071);
  tmp = (in32_val >> 21);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (17 - 6);
  output[5] = base + tmp;
  output[6] = base + ((in32_val >> 6) & 131071);
  tmp = (in32_val >> 23);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (17 - 8);
  output[7] = base + tmp;
  let consumed = offset - 3;
  return consumed as u32;
}
pub fn pack18_8(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (18 - 4);
  tmp |= (input[2] - base) << 4;
  tmp |= (input[3] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (18 - 8);
  tmp |= (input[4] - base) << 8;
  tmp |= (input[5] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (18 - 12);
  tmp |= (input[6] - base) << 12;
  tmp |= (input[7] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (18 - 16);
  /* remaining: 16 bits */
  output[offset..offset+2].copy_from_slice(&tmp.to_ne_bytes()[..2]);
  offset += 2;
  return offset as u32;
}
pub fn unpack18_8(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 262143);
  tmp = (in32_val >> 18);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (18 - 4);
  output[1] = base + tmp;
  output[2] = base + ((in32_val >> 4) & 262143);
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (18 - 8);
  output[3] = base + tmp;
  output[4] = base + ((in32_val >> 8) & 262143);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (18 - 12);
  output[5] = base + tmp;
  output[6] = base + ((in32_val >> 12) & 262143);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (18 - 16);
  output[7] = base + tmp;
  let consumed = offset - 2;
  return consumed as u32;
}
pub fn pack19_8(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 19;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (19 - 6);
  tmp |= (input[2] - base) << 6;
  tmp |= (input[3] - base) << 25;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (19 - 12);
  tmp |= (input[4] - base) << 12;
  tmp |= (input[5] - base) << 31;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (19 - 18);
  tmp |= (input[6] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (19 - 5);
  tmp |= (input[7] - base) << 5;
  /* remaining: 8 bits */
  output[offset..offset+3].copy_from_slice(&tmp.to_ne_bytes()[..3]);
  offset += 3;
  return offset as u32;
}
pub fn unpack19_8(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 524287);
  tmp = (in32_val >> 19);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 63) << (19 - 6);
  output[1] = base + tmp;
  output[2] = base + ((in32_val >> 6) & 524287);
  tmp = (in32_val >> 25);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (19 - 12);
  output[3] = base + tmp;
  output[4] = base + ((in32_val >> 12) & 524287);
  tmp = (in32_val >> 31);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 262143) << (19 - 18);
  output[5] = base + tmp;
  tmp = (in32_val >> 18);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 31) << (19 - 5);
  output[6] = base + tmp;
  output[7] = base + ((in32_val >> 5) & 524287);
  let consumed = offset - 1;
  return consumed as u32;
}
pub fn pack20_8(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (20 - 8);
  tmp |= (input[2] - base) << 8;
  tmp |= (input[3] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (20 - 16);
  tmp |= (input[4] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (20 - 4);
  tmp |= (input[5] - base) << 4;
  tmp |= (input[6] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (20 - 12);
  tmp |= (input[7] - base) << 12;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack20_8(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 1048575);
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (20 - 8);
  output[1] = base + tmp;
  output[2] = base + ((in32_val >> 8) & 1048575);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (20 - 16);
  output[3] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (20 - 4);
  output[4] = base + tmp;
  output[5] = base + ((in32_val >> 4) & 1048575);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (20 - 12);
  output[6] = base + tmp;
  output[7] = base + ((in32_val >> 12) & 1048575);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack21_8(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 21;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (21 - 10);
  tmp |= (input[2] - base) << 10;
  tmp |= (input[3] - base) << 31;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (21 - 20);
  tmp |= (input[4] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (21 - 9);
  tmp |= (input[5] - base) << 9;
  tmp |= (input[6] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (21 - 19);
  tmp |= (input[7] - base) << 19;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (21 - 8);
  /* remaining: 24 bits */
  output[offset..offset+1].copy_from_slice(&tmp.to_ne_bytes()[..1]);
  offset += 1;
  return offset as u32;
}
pub fn unpack21_8(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 2097151);
  tmp = (in32_val >> 21);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1023) << (21 - 10);
  output[1] = base + tmp;
  output[2] = base + ((in32_val >> 10) & 2097151);
  tmp = (in32_val >> 31);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1048575) << (21 - 20);
  output[3] = base + tmp;
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 511) << (21 - 9);
  output[4] = base + tmp;
  output[5] = base + ((in32_val >> 9) & 2097151);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 524287) << (21 - 19);
  output[6] = base + tmp;
  tmp = (in32_val >> 19);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (21 - 8);
  output[7] = base + tmp;
  let consumed = offset - 3;
  return consumed as u32;
}
pub fn pack22_8(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (22 - 12);
  tmp |= (input[2] - base) << 12;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (22 - 2);
  tmp |= (input[3] - base) << 2;
  tmp |= (input[4] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (22 - 14);
  tmp |= (input[5] - base) << 14;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (22 - 4);
  tmp |= (input[6] - base) << 4;
  tmp |= (input[7] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (22 - 16);
  /* remaining: 16 bits */
  output[offset..offset+2].copy_from_slice(&tmp.to_ne_bytes()[..2]);
  offset += 2;
  return offset as u32;
}
pub fn unpack22_8(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 4194303);
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (22 - 12);
  output[1] = base + tmp;
  tmp = (in32_val >> 12);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (22 - 2);
  output[2] = base + tmp;
  output[3] = base + ((in32_val >> 2) & 4194303);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16383) << (22 - 14);
  output[4] = base + tmp;
  tmp = (in32_val >> 14);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (22 - 4);
  output[5] = base + tmp;
  output[6] = base + ((in32_val >> 4) & 4194303);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (22 - 16);
  output[7] = base + tmp;
  let consumed = offset - 2;
  return consumed as u32;
}
pub fn pack23_8(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 23;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (23 - 14);
  tmp |= (input[2] - base) << 14;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (23 - 5);
  tmp |= (input[3] - base) << 5;
  tmp |= (input[4] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (23 - 19);
  tmp |= (input[5] - base) << 19;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (23 - 10);
  tmp |= (input[6] - base) << 10;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (23 - 1);
  tmp |= (input[7] - base) << 1;
  /* remaining: 8 bits */
  output[offset..offset+3].copy_from_slice(&tmp.to_ne_bytes()[..3]);
  offset += 3;
  return offset as u32;
}
pub fn unpack23_8(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 8388607);
  tmp = (in32_val >> 23);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16383) << (23 - 14);
  output[1] = base + tmp;
  tmp = (in32_val >> 14);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 31) << (23 - 5);
  output[2] = base + tmp;
  output[3] = base + ((in32_val >> 5) & 8388607);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 524287) << (23 - 19);
  output[4] = base + tmp;
  tmp = (in32_val >> 19);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1023) << (23 - 10);
  output[5] = base + tmp;
  tmp = (in32_val >> 10);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1) << (23 - 1);
  output[6] = base + tmp;
  output[7] = base + ((in32_val >> 1) & 8388607);
  let consumed = offset - 1;
  return consumed as u32;
}
pub fn pack24_8(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (24 - 16);
  tmp |= (input[2] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (24 - 8);
  tmp |= (input[3] - base) << 8;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) << 0;
  tmp |= (input[5] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (24 - 16);
  tmp |= (input[6] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (24 - 8);
  tmp |= (input[7] - base) << 8;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack24_8(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 16777215);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (24 - 16);
  output[1] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (24 - 8);
  output[2] = base + tmp;
  output[3] = base + ((in32_val >> 8) & 16777215);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  output[4] = base + ((in32_val >> 0) & 16777215);
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (24 - 16);
  output[5] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (24 - 8);
  output[6] = base + tmp;
  output[7] = base + ((in32_val >> 8) & 16777215);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack25_8(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 25;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (25 - 18);
  tmp |= (input[2] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (25 - 11);
  tmp |= (input[3] - base) << 11;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (25 - 4);
  tmp |= (input[4] - base) << 4;
  tmp |= (input[5] - base) << 29;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (25 - 22);
  tmp |= (input[6] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (25 - 15);
  tmp |= (input[7] - base) << 15;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (25 - 8);
  /* remaining: 24 bits */
  output[offset..offset+1].copy_from_slice(&tmp.to_ne_bytes()[..1]);
  offset += 1;
  return offset as u32;
}
pub fn unpack25_8(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 33554431);
  tmp = (in32_val >> 25);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 262143) << (25 - 18);
  output[1] = base + tmp;
  tmp = (in32_val >> 18);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 2047) << (25 - 11);
  output[2] = base + tmp;
  tmp = (in32_val >> 11);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (25 - 4);
  output[3] = base + tmp;
  output[4] = base + ((in32_val >> 4) & 33554431);
  tmp = (in32_val >> 29);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4194303) << (25 - 22);
  output[5] = base + tmp;
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 32767) << (25 - 15);
  output[6] = base + tmp;
  tmp = (in32_val >> 15);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (25 - 8);
  output[7] = base + tmp;
  let consumed = offset - 3;
  return consumed as u32;
}
pub fn pack26_8(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (26 - 20);
  tmp |= (input[2] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (26 - 14);
  tmp |= (input[3] - base) << 14;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (26 - 8);
  tmp |= (input[4] - base) << 8;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (26 - 2);
  tmp |= (input[5] - base) << 2;
  tmp |= (input[6] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (26 - 22);
  tmp |= (input[7] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (26 - 16);
  /* remaining: 16 bits */
  output[offset..offset+2].copy_from_slice(&tmp.to_ne_bytes()[..2]);
  offset += 2;
  return offset as u32;
}
pub fn unpack26_8(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 67108863);
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1048575) << (26 - 20);
  output[1] = base + tmp;
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16383) << (26 - 14);
  output[2] = base + tmp;
  tmp = (in32_val >> 14);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (26 - 8);
  output[3] = base + tmp;
  tmp = (in32_val >> 8);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (26 - 2);
  output[4] = base + tmp;
  output[5] = base + ((in32_val >> 2) & 67108863);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4194303) << (26 - 22);
  output[6] = base + tmp;
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (26 - 16);
  output[7] = base + tmp;
  let consumed = offset - 2;
  return consumed as u32;
}
pub fn pack27_8(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 27;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (27 - 22);
  tmp |= (input[2] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (27 - 17);
  tmp |= (input[3] - base) << 17;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (27 - 12);
  tmp |= (input[4] - base) << 12;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (27 - 7);
  tmp |= (input[5] - base) << 7;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (27 - 2);
  tmp |= (input[6] - base) << 2;
  tmp |= (input[7] - base) << 29;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (27 - 24);
  /* remaining: 8 bits */
  output[offset..offset+3].copy_from_slice(&tmp.to_ne_bytes()[..3]);
  offset += 3;
  return offset as u32;
}
pub fn unpack27_8(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 134217727);
  tmp = (in32_val >> 27);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4194303) << (27 - 22);
  output[1] = base + tmp;
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 131071) << (27 - 17);
  output[2] = base + tmp;
  tmp = (in32_val >> 17);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (27 - 12);
  output[3] = base + tmp;
  tmp = (in32_val >> 12);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 127) << (27 - 7);
  output[4] = base + tmp;
  tmp = (in32_val >> 7);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 3) << (27 - 2);
  output[5] = base + tmp;
  output[6] = base + ((in32_val >> 2) & 134217727);
  tmp = (in32_val >> 29);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16777215) << (27 - 24);
  output[7] = base + tmp;
  let consumed = offset - 1;
  return consumed as u32;
}
pub fn pack28_8(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (28 - 24);
  tmp |= (input[2] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (28 - 20);
  tmp |= (input[3] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (28 - 16);
  tmp |= (input[4] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (28 - 12);
  tmp |= (input[5] - base) << 12;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (28 - 8);
  tmp |= (input[6] - base) << 8;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (28 - 4);
  tmp |= (input[7] - base) << 4;
  /* remaining: 0 bits */
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes()[..4]);
  offset += 4;
  return offset as u32;
}
pub fn unpack28_8(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 268435455);
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16777215) << (28 - 24);
  output[1] = base + tmp;
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1048575) << (28 - 20);
  output[2] = base + tmp;
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (28 - 16);
  output[3] = base + tmp;
  tmp = (in32_val >> 16);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4095) << (28 - 12);
  output[4] = base + tmp;
  tmp = (in32_val >> 12);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (28 - 8);
  output[5] = base + tmp;
  tmp = (in32_val >> 8);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 15) << (28 - 4);
  output[6] = base + tmp;
  output[7] = base + ((in32_val >> 4) & 268435455);
  let consumed = offset;
  return consumed as u32;
}
pub fn pack29_8(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 29;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (29 - 26);
  tmp |= (input[2] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (29 - 23);
  tmp |= (input[3] - base) << 23;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (29 - 20);
  tmp |= (input[4] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (29 - 17);
  tmp |= (input[5] - base) << 17;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (29 - 14);
  tmp |= (input[6] - base) << 14;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (29 - 11);
  tmp |= (input[7] - base) << 11;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (29 - 8);
  /* remaining: 24 bits */
  output[offset..offset+1].copy_from_slice(&tmp.to_ne_bytes()[..1]);
  offset += 1;
  return offset as u32;
}
pub fn unpack29_8(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 536870911);
  tmp = (in32_val >> 29);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 67108863) << (29 - 26);
  output[1] = base + tmp;
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 8388607) << (29 - 23);
  output[2] = base + tmp;
  tmp = (in32_val >> 23);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1048575) << (29 - 20);
  output[3] = base + tmp;
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 131071) << (29 - 17);
  output[4] = base + tmp;
  tmp = (in32_val >> 17);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16383) << (29 - 14);
  output[5] = base + tmp;
  tmp = (in32_val >> 14);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 2047) << (29 - 11);
  output[6] = base + tmp;
  tmp = (in32_val >> 11);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 255) << (29 - 8);
  output[7] = base + tmp;
  let consumed = offset - 3;
  return consumed as u32;
}
pub fn pack30_8(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (30 - 28);
  tmp |= (input[2] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (30 - 26);
  tmp |= (input[3] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (30 - 24);
  tmp |= (input[4] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (30 - 22);
  tmp |= (input[5] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (30 - 20);
  tmp |= (input[6] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (30 - 18);
  tmp |= (input[7] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (30 - 16);
  /* remaining: 16 bits */
  output[offset..offset+2].copy_from_slice(&tmp.to_ne_bytes()[..2]);
  offset += 2;
  return offset as u32;
}
pub fn unpack30_8(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 1073741823);
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 268435455) << (30 - 28);
  output[1] = base + tmp;
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 67108863) << (30 - 26);
  output[2] = base + tmp;
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16777215) << (30 - 24);
  output[3] = base + tmp;
  tmp = (in32_val >> 24);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 4194303) << (30 - 22);
  output[4] = base + tmp;
  tmp = (in32_val >> 22);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1048575) << (30 - 20);
  output[5] = base + tmp;
  tmp = (in32_val >> 20);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 262143) << (30 - 18);
  output[6] = base + tmp;
  tmp = (in32_val >> 18);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 65535) << (30 - 16);
  output[7] = base + tmp;
  let consumed = offset - 2;
  return consumed as u32;
}
pub fn pack31_8(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  let mut tmp: u32 = 0;
  let mut length: u32 = 0;
  let mut offset: usize = 0;
  tmp  = (input[0] - base) << 0;
  tmp |= (input[1] - base) << 31;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (31 - 30);
  tmp |= (input[2] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (31 - 29);
  tmp |= (input[3] - base) << 29;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (31 - 28);
  tmp |= (input[4] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (31 - 27);
  tmp |= (input[5] - base) << 27;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (31 - 26);
  tmp |= (input[6] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (31 - 25);
  tmp |= (input[7] - base) << 25;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (31 - 24);
  /* remaining: 8 bits */
  output[offset..offset+3].copy_from_slice(&tmp.to_ne_bytes()[..3]);
  offset += 3;
  return offset as u32;
}
pub fn unpack31_8(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  let mut offset: usize = 0;
  let mut tmp: u32 = 0;
  let mut in32_val = u32::from_ne_bytes(input[0..4].try_into().unwrap());
  offset += 4;
  output[0] = base + ((in32_val >> 0) & 2147483647);
  tmp = (in32_val >> 31);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 1073741823) << (31 - 30);
  output[1] = base + tmp;
  tmp = (in32_val >> 30);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 536870911) << (31 - 29);
  output[2] = base + tmp;
  tmp = (in32_val >> 29);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 268435455) << (31 - 28);
  output[3] = base + tmp;
  tmp = (in32_val >> 28);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 134217727) << (31 - 27);
  output[4] = base + tmp;
  tmp = (in32_val >> 27);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 67108863) << (31 - 26);
  output[5] = base + tmp;
  tmp = (in32_val >> 26);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 33554431) << (31 - 25);
  output[6] = base + tmp;
  tmp = (in32_val >> 25);
  in32_val = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  tmp |= (in32_val & 16777215) << (31 - 24);
  output[7] = base + tmp;
  let consumed = offset - 1;
  return consumed as u32;
}
pub fn pack32_8(base: u32, input: &[u32], output: &mut [u8]) -> u32 {
  for i in 0..8 {
    let val = input[i] - base;
    output[i*4..(i+1)*4].copy_from_slice(&val.to_ne_bytes());
  }
  return 8 * 4;
}
pub fn unpack32_8(base: u32, input: &[u8], output: &mut [u32]) -> u32 {
  for i in 0..8 {
    let val = u32::from_ne_bytes(input[i*4..(i+1)*4].try_into().unwrap());
    output[i] = base + val;
  }
  return 8 * 4;
}
pub fn pack1_x(base: u32, input: &[u32], output: &mut [u8], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  tmp  = (input[0] - base) << 0;
  if length == 1 {
    let rem = (((length * 1) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 1) + 7) / 8);
  }
  tmp |= (input[1] - base) << 1;
  if length == 2 {
    let rem = (((length * 1) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 1) + 7) / 8);
  }
  tmp |= (input[2] - base) << 2;
  if length == 3 {
    let rem = (((length * 1) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 1) + 7) / 8);
  }
  tmp |= (input[3] - base) << 3;
  if length == 4 {
    let rem = (((length * 1) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 1) + 7) / 8);
  }
  tmp |= (input[4] - base) << 4;
  if length == 5 {
    let rem = (((length * 1) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 1) + 7) / 8);
  }
  tmp |= (input[5] - base) << 5;
  if length == 6 {
    let rem = (((length * 1) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 1) + 7) / 8);
  }
  tmp |= (input[6] - base) << 6;
  if length == 7 {
    let rem = (((length * 1) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 1) + 7) / 8);
  }
  tmp |= (input[7] - base) << 7;
  if length == 8 {
    let rem = (((length * 1) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 1) + 7) / 8);
  }
  unimplemented!()
}
pub fn unpack1_x(base: u32, input: &[u8], output: &mut [u32], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mask = 1;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[0] = base + ((tmp >> 0) & mask);
  if length == 1 { return (((length * 1) + 7) / 8); }
  output[1] = base + ((tmp >> 1) & mask);
  if length == 2 { return (((length * 1) + 7) / 8); }
  output[2] = base + ((tmp >> 2) & mask);
  if length == 3 { return (((length * 1) + 7) / 8); }
  output[3] = base + ((tmp >> 3) & mask);
  if length == 4 { return (((length * 1) + 7) / 8); }
  output[4] = base + ((tmp >> 4) & mask);
  if length == 5 { return (((length * 1) + 7) / 8); }
  output[5] = base + ((tmp >> 5) & mask);
  if length == 6 { return (((length * 1) + 7) / 8); }
  output[6] = base + ((tmp >> 6) & mask);
  if length == 7 { return (((length * 1) + 7) / 8); }
  output[7] = base + ((tmp >> 7) & mask);
  if length == 8 { return (((length * 1) + 7) / 8); }
  unimplemented!()
}
pub fn linsearch1_x(base: u32, input: &[u8], length: u32, value: u32, found: &mut i32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mut val = value - base;
  let mask = 1;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 0;
    return 0;
  }
  if length == 1 { return (((length * 1) + 7) / 8); }
  if ((tmp >> 1) & mask) == val {
    *found = 1;
    return 1;
  }
  if length == 2 { return (((length * 1) + 7) / 8); }
  if ((tmp >> 2) & mask) == val {
    *found = 2;
    return 2;
  }
  if length == 3 { return (((length * 1) + 7) / 8); }
  if ((tmp >> 3) & mask) == val {
    *found = 3;
    return 3;
  }
  if length == 4 { return (((length * 1) + 7) / 8); }
  if ((tmp >> 4) & mask) == val {
    *found = 4;
    return 4;
  }
  if length == 5 { return (((length * 1) + 7) / 8); }
  if ((tmp >> 5) & mask) == val {
    *found = 5;
    return 5;
  }
  if length == 6 { return (((length * 1) + 7) / 8); }
  if ((tmp >> 6) & mask) == val {
    *found = 6;
    return 6;
  }
  if length == 7 { return (((length * 1) + 7) / 8); }
  if ((tmp >> 7) & mask) == val {
    *found = 7;
    return 7;
  }
  if length == 8 { return (((length * 1) + 7) / 8); }
  unimplemented!()
}
pub fn pack2_x(base: u32, input: &[u32], output: &mut [u8], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  tmp  = (input[0] - base) << 0;
  if length == 1 {
    let rem = (((length * 2) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 2) + 7) / 8);
  }
  tmp |= (input[1] - base) << 2;
  if length == 2 {
    let rem = (((length * 2) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 2) + 7) / 8);
  }
  tmp |= (input[2] - base) << 4;
  if length == 3 {
    let rem = (((length * 2) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 2) + 7) / 8);
  }
  tmp |= (input[3] - base) << 6;
  if length == 4 {
    let rem = (((length * 2) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 2) + 7) / 8);
  }
  tmp |= (input[4] - base) << 8;
  if length == 5 {
    let rem = (((length * 2) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 2) + 7) / 8);
  }
  tmp |= (input[5] - base) << 10;
  if length == 6 {
    let rem = (((length * 2) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 2) + 7) / 8);
  }
  tmp |= (input[6] - base) << 12;
  if length == 7 {
    let rem = (((length * 2) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 2) + 7) / 8);
  }
  tmp |= (input[7] - base) << 14;
  if length == 8 {
    let rem = (((length * 2) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 2) + 7) / 8);
  }
  unimplemented!()
}
pub fn unpack2_x(base: u32, input: &[u8], output: &mut [u32], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mask = 3;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[0] = base + ((tmp >> 0) & mask);
  if length == 1 { return (((length * 2) + 7) / 8); }
  output[1] = base + ((tmp >> 2) & mask);
  if length == 2 { return (((length * 2) + 7) / 8); }
  output[2] = base + ((tmp >> 4) & mask);
  if length == 3 { return (((length * 2) + 7) / 8); }
  output[3] = base + ((tmp >> 6) & mask);
  if length == 4 { return (((length * 2) + 7) / 8); }
  output[4] = base + ((tmp >> 8) & mask);
  if length == 5 { return (((length * 2) + 7) / 8); }
  output[5] = base + ((tmp >> 10) & mask);
  if length == 6 { return (((length * 2) + 7) / 8); }
  output[6] = base + ((tmp >> 12) & mask);
  if length == 7 { return (((length * 2) + 7) / 8); }
  output[7] = base + ((tmp >> 14) & mask);
  if length == 8 { return (((length * 2) + 7) / 8); }
  unimplemented!()
}
pub fn linsearch2_x(base: u32, input: &[u8], length: u32, value: u32, found: &mut i32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mut val = value - base;
  let mask = 3;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 0;
    return 0;
  }
  if length == 1 { return (((length * 2) + 7) / 8); }
  if ((tmp >> 2) & mask) == val {
    *found = 1;
    return 1;
  }
  if length == 2 { return (((length * 2) + 7) / 8); }
  if ((tmp >> 4) & mask) == val {
    *found = 2;
    return 2;
  }
  if length == 3 { return (((length * 2) + 7) / 8); }
  if ((tmp >> 6) & mask) == val {
    *found = 3;
    return 3;
  }
  if length == 4 { return (((length * 2) + 7) / 8); }
  if ((tmp >> 8) & mask) == val {
    *found = 4;
    return 4;
  }
  if length == 5 { return (((length * 2) + 7) / 8); }
  if ((tmp >> 10) & mask) == val {
    *found = 5;
    return 5;
  }
  if length == 6 { return (((length * 2) + 7) / 8); }
  if ((tmp >> 12) & mask) == val {
    *found = 6;
    return 6;
  }
  if length == 7 { return (((length * 2) + 7) / 8); }
  if ((tmp >> 14) & mask) == val {
    *found = 7;
    return 7;
  }
  if length == 8 { return (((length * 2) + 7) / 8); }
  unimplemented!()
}
pub fn pack3_x(base: u32, input: &[u32], output: &mut [u8], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  tmp  = (input[0] - base) << 0;
  if length == 1 {
    let rem = (((length * 3) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 3) + 7) / 8);
  }
  tmp |= (input[1] - base) << 3;
  if length == 2 {
    let rem = (((length * 3) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 3) + 7) / 8);
  }
  tmp |= (input[2] - base) << 6;
  if length == 3 {
    let rem = (((length * 3) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 3) + 7) / 8);
  }
  tmp |= (input[3] - base) << 9;
  if length == 4 {
    let rem = (((length * 3) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 3) + 7) / 8);
  }
  tmp |= (input[4] - base) << 12;
  if length == 5 {
    let rem = (((length * 3) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 3) + 7) / 8);
  }
  tmp |= (input[5] - base) << 15;
  if length == 6 {
    let rem = (((length * 3) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 3) + 7) / 8);
  }
  tmp |= (input[6] - base) << 18;
  if length == 7 {
    let rem = (((length * 3) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 3) + 7) / 8);
  }
  tmp |= (input[7] - base) << 21;
  if length == 8 {
    let rem = (((length * 3) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 3) + 7) / 8);
  }
  unimplemented!()
}
pub fn unpack3_x(base: u32, input: &[u8], output: &mut [u32], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mask = 7;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[0] = base + ((tmp >> 0) & mask);
  if length == 1 { return (((length * 3) + 7) / 8); }
  output[1] = base + ((tmp >> 3) & mask);
  if length == 2 { return (((length * 3) + 7) / 8); }
  output[2] = base + ((tmp >> 6) & mask);
  if length == 3 { return (((length * 3) + 7) / 8); }
  output[3] = base + ((tmp >> 9) & mask);
  if length == 4 { return (((length * 3) + 7) / 8); }
  output[4] = base + ((tmp >> 12) & mask);
  if length == 5 { return (((length * 3) + 7) / 8); }
  output[5] = base + ((tmp >> 15) & mask);
  if length == 6 { return (((length * 3) + 7) / 8); }
  output[6] = base + ((tmp >> 18) & mask);
  if length == 7 { return (((length * 3) + 7) / 8); }
  output[7] = base + ((tmp >> 21) & mask);
  if length == 8 { return (((length * 3) + 7) / 8); }
  unimplemented!()
}
pub fn linsearch3_x(base: u32, input: &[u8], length: u32, value: u32, found: &mut i32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mut val = value - base;
  let mask = 7;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 0;
    return 0;
  }
  if length == 1 { return (((length * 3) + 7) / 8); }
  if ((tmp >> 3) & mask) == val {
    *found = 1;
    return 1;
  }
  if length == 2 { return (((length * 3) + 7) / 8); }
  if ((tmp >> 6) & mask) == val {
    *found = 2;
    return 2;
  }
  if length == 3 { return (((length * 3) + 7) / 8); }
  if ((tmp >> 9) & mask) == val {
    *found = 3;
    return 3;
  }
  if length == 4 { return (((length * 3) + 7) / 8); }
  if ((tmp >> 12) & mask) == val {
    *found = 4;
    return 4;
  }
  if length == 5 { return (((length * 3) + 7) / 8); }
  if ((tmp >> 15) & mask) == val {
    *found = 5;
    return 5;
  }
  if length == 6 { return (((length * 3) + 7) / 8); }
  if ((tmp >> 18) & mask) == val {
    *found = 6;
    return 6;
  }
  if length == 7 { return (((length * 3) + 7) / 8); }
  if ((tmp >> 21) & mask) == val {
    *found = 7;
    return 7;
  }
  if length == 8 { return (((length * 3) + 7) / 8); }
  unimplemented!()
}
pub fn pack4_x(base: u32, input: &[u32], output: &mut [u8], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  tmp  = (input[0] - base) << 0;
  if length == 1 {
    let rem = (((length * 4) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 4) + 7) / 8);
  }
  tmp |= (input[1] - base) << 4;
  if length == 2 {
    let rem = (((length * 4) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 4) + 7) / 8);
  }
  tmp |= (input[2] - base) << 8;
  if length == 3 {
    let rem = (((length * 4) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 4) + 7) / 8);
  }
  tmp |= (input[3] - base) << 12;
  if length == 4 {
    let rem = (((length * 4) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 4) + 7) / 8);
  }
  tmp |= (input[4] - base) << 16;
  if length == 5 {
    let rem = (((length * 4) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 4) + 7) / 8);
  }
  tmp |= (input[5] - base) << 20;
  if length == 6 {
    let rem = (((length * 4) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 4) + 7) / 8);
  }
  tmp |= (input[6] - base) << 24;
  if length == 7 {
    let rem = (((length * 4) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 4) + 7) / 8);
  }
  tmp |= (input[7] - base) << 28;
  if length == 8 {
    let rem = (((length * 4) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 4) + 7) / 8);
  }
  unimplemented!()
}
pub fn unpack4_x(base: u32, input: &[u8], output: &mut [u32], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mask = 15;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[0] = base + ((tmp >> 0) & mask);
  if length == 1 { return (((length * 4) + 7) / 8); }
  output[1] = base + ((tmp >> 4) & mask);
  if length == 2 { return (((length * 4) + 7) / 8); }
  output[2] = base + ((tmp >> 8) & mask);
  if length == 3 { return (((length * 4) + 7) / 8); }
  output[3] = base + ((tmp >> 12) & mask);
  if length == 4 { return (((length * 4) + 7) / 8); }
  output[4] = base + ((tmp >> 16) & mask);
  if length == 5 { return (((length * 4) + 7) / 8); }
  output[5] = base + ((tmp >> 20) & mask);
  if length == 6 { return (((length * 4) + 7) / 8); }
  output[6] = base + ((tmp >> 24) & mask);
  if length == 7 { return (((length * 4) + 7) / 8); }
  output[7] = base + ((tmp >> 28) & mask);
  if length == 8 { return (((length * 4) + 7) / 8); }
  unimplemented!()
}
pub fn linsearch4_x(base: u32, input: &[u8], length: u32, value: u32, found: &mut i32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mut val = value - base;
  let mask = 15;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 0;
    return 0;
  }
  if length == 1 { return (((length * 4) + 7) / 8); }
  if ((tmp >> 4) & mask) == val {
    *found = 1;
    return 1;
  }
  if length == 2 { return (((length * 4) + 7) / 8); }
  if ((tmp >> 8) & mask) == val {
    *found = 2;
    return 2;
  }
  if length == 3 { return (((length * 4) + 7) / 8); }
  if ((tmp >> 12) & mask) == val {
    *found = 3;
    return 3;
  }
  if length == 4 { return (((length * 4) + 7) / 8); }
  if ((tmp >> 16) & mask) == val {
    *found = 4;
    return 4;
  }
  if length == 5 { return (((length * 4) + 7) / 8); }
  if ((tmp >> 20) & mask) == val {
    *found = 5;
    return 5;
  }
  if length == 6 { return (((length * 4) + 7) / 8); }
  if ((tmp >> 24) & mask) == val {
    *found = 6;
    return 6;
  }
  if length == 7 { return (((length * 4) + 7) / 8); }
  if ((tmp >> 28) & mask) == val {
    *found = 7;
    return 7;
  }
  if length == 8 { return (((length * 4) + 7) / 8); }
  unimplemented!()
}
pub fn pack5_x(base: u32, input: &[u32], output: &mut [u8], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  tmp  = (input[0] - base) << 0;
  if length == 1 {
    let rem = (((length * 5) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 5) + 7) / 8);
  }
  tmp |= (input[1] - base) << 5;
  if length == 2 {
    let rem = (((length * 5) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 5) + 7) / 8);
  }
  tmp |= (input[2] - base) << 10;
  if length == 3 {
    let rem = (((length * 5) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 5) + 7) / 8);
  }
  tmp |= (input[3] - base) << 15;
  if length == 4 {
    let rem = (((length * 5) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 5) + 7) / 8);
  }
  tmp |= (input[4] - base) << 20;
  if length == 5 {
    let rem = (((length * 5) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 5) + 7) / 8);
  }
  tmp |= (input[5] - base) << 25;
  if length == 6 {
    let rem = (((length * 5) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 5) + 7) / 8);
  }
  tmp |= (input[6] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (5 - 3);
  if length == 7 {
    let rem = (((length * 5) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 5) + 7) / 8);
  }
  tmp |= (input[7] - base) << 3;
  if length == 8 {
    let rem = (((length * 5) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 5) + 7) / 8);
  }
  unimplemented!()
}
pub fn unpack5_x(base: u32, input: &[u8], output: &mut [u32], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mask = 31;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[0] = base + ((tmp >> 0) & mask);
  if length == 1 { return (((length * 5) + 7) / 8); }
  output[1] = base + ((tmp >> 5) & mask);
  if length == 2 { return (((length * 5) + 7) / 8); }
  output[2] = base + ((tmp >> 10) & mask);
  if length == 3 { return (((length * 5) + 7) / 8); }
  output[3] = base + ((tmp >> 15) & mask);
  if length == 4 { return (((length * 5) + 7) / 8); }
  output[4] = base + ((tmp >> 20) & mask);
  if length == 5 { return (((length * 5) + 7) / 8); }
  output[5] = base + ((tmp >> 25) & mask);
  if length == 6 { return (((length * 5) + 7) / 8); }
  let mut tmp2 = tmp >> 30;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 7) << (5 - 3);
  output[6] = base + tmp2;
  if length == 7 { return (((length * 5) + 7) / 8); }
  output[7] = base + ((tmp >> 3) & mask);
  if length == 8 { return (((length * 5) + 7) / 8); }
  unimplemented!()
}
pub fn linsearch5_x(base: u32, input: &[u8], length: u32, value: u32, found: &mut i32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mut val = value - base;
  let mask = 31;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 0;
    return 0;
  }
  if length == 1 { return (((length * 5) + 7) / 8); }
  if ((tmp >> 5) & mask) == val {
    *found = 1;
    return 1;
  }
  if length == 2 { return (((length * 5) + 7) / 8); }
  if ((tmp >> 10) & mask) == val {
    *found = 2;
    return 2;
  }
  if length == 3 { return (((length * 5) + 7) / 8); }
  if ((tmp >> 15) & mask) == val {
    *found = 3;
    return 3;
  }
  if length == 4 { return (((length * 5) + 7) / 8); }
  if ((tmp >> 20) & mask) == val {
    *found = 4;
    return 4;
  }
  if length == 5 { return (((length * 5) + 7) / 8); }
  if ((tmp >> 25) & mask) == val {
    *found = 5;
    return 5;
  }
  if length == 6 { return (((length * 5) + 7) / 8); }
  let tmp2 = tmp >> 30;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 7) << (5 - 3)) == val {
    *found = 6;
    return 6;
  }
  if length == 7 { return (((length * 5) + 7) / 8); }
  if ((tmp >> 3) & mask) == val {
    *found = 7;
    return 7;
  }
  if length == 8 { return (((length * 5) + 7) / 8); }
  unimplemented!()
}
pub fn pack6_x(base: u32, input: &[u32], output: &mut [u8], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  tmp  = (input[0] - base) << 0;
  if length == 1 {
    let rem = (((length * 6) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 6) + 7) / 8);
  }
  tmp |= (input[1] - base) << 6;
  if length == 2 {
    let rem = (((length * 6) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 6) + 7) / 8);
  }
  tmp |= (input[2] - base) << 12;
  if length == 3 {
    let rem = (((length * 6) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 6) + 7) / 8);
  }
  tmp |= (input[3] - base) << 18;
  if length == 4 {
    let rem = (((length * 6) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 6) + 7) / 8);
  }
  tmp |= (input[4] - base) << 24;
  if length == 5 {
    let rem = (((length * 6) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 6) + 7) / 8);
  }
  tmp |= (input[5] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (6 - 4);
  if length == 6 {
    let rem = (((length * 6) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 6) + 7) / 8);
  }
  tmp |= (input[6] - base) << 4;
  if length == 7 {
    let rem = (((length * 6) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 6) + 7) / 8);
  }
  tmp |= (input[7] - base) << 10;
  if length == 8 {
    let rem = (((length * 6) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 6) + 7) / 8);
  }
  unimplemented!()
}
pub fn unpack6_x(base: u32, input: &[u8], output: &mut [u32], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mask = 63;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[0] = base + ((tmp >> 0) & mask);
  if length == 1 { return (((length * 6) + 7) / 8); }
  output[1] = base + ((tmp >> 6) & mask);
  if length == 2 { return (((length * 6) + 7) / 8); }
  output[2] = base + ((tmp >> 12) & mask);
  if length == 3 { return (((length * 6) + 7) / 8); }
  output[3] = base + ((tmp >> 18) & mask);
  if length == 4 { return (((length * 6) + 7) / 8); }
  output[4] = base + ((tmp >> 24) & mask);
  if length == 5 { return (((length * 6) + 7) / 8); }
  let mut tmp2 = tmp >> 30;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 15) << (6 - 4);
  output[5] = base + tmp2;
  if length == 6 { return (((length * 6) + 7) / 8); }
  output[6] = base + ((tmp >> 4) & mask);
  if length == 7 { return (((length * 6) + 7) / 8); }
  output[7] = base + ((tmp >> 10) & mask);
  if length == 8 { return (((length * 6) + 7) / 8); }
  unimplemented!()
}
pub fn linsearch6_x(base: u32, input: &[u8], length: u32, value: u32, found: &mut i32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mut val = value - base;
  let mask = 63;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 0;
    return 0;
  }
  if length == 1 { return (((length * 6) + 7) / 8); }
  if ((tmp >> 6) & mask) == val {
    *found = 1;
    return 1;
  }
  if length == 2 { return (((length * 6) + 7) / 8); }
  if ((tmp >> 12) & mask) == val {
    *found = 2;
    return 2;
  }
  if length == 3 { return (((length * 6) + 7) / 8); }
  if ((tmp >> 18) & mask) == val {
    *found = 3;
    return 3;
  }
  if length == 4 { return (((length * 6) + 7) / 8); }
  if ((tmp >> 24) & mask) == val {
    *found = 4;
    return 4;
  }
  if length == 5 { return (((length * 6) + 7) / 8); }
  let tmp2 = tmp >> 30;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 15) << (6 - 4)) == val {
    *found = 5;
    return 5;
  }
  if length == 6 { return (((length * 6) + 7) / 8); }
  if ((tmp >> 4) & mask) == val {
    *found = 6;
    return 6;
  }
  if length == 7 { return (((length * 6) + 7) / 8); }
  if ((tmp >> 10) & mask) == val {
    *found = 7;
    return 7;
  }
  if length == 8 { return (((length * 6) + 7) / 8); }
  unimplemented!()
}
pub fn pack7_x(base: u32, input: &[u32], output: &mut [u8], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  tmp  = (input[0] - base) << 0;
  if length == 1 {
    let rem = (((length * 7) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 7) + 7) / 8);
  }
  tmp |= (input[1] - base) << 7;
  if length == 2 {
    let rem = (((length * 7) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 7) + 7) / 8);
  }
  tmp |= (input[2] - base) << 14;
  if length == 3 {
    let rem = (((length * 7) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 7) + 7) / 8);
  }
  tmp |= (input[3] - base) << 21;
  if length == 4 {
    let rem = (((length * 7) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 7) + 7) / 8);
  }
  tmp |= (input[4] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (7 - 3);
  if length == 5 {
    let rem = (((length * 7) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 7) + 7) / 8);
  }
  tmp |= (input[5] - base) << 3;
  if length == 6 {
    let rem = (((length * 7) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 7) + 7) / 8);
  }
  tmp |= (input[6] - base) << 10;
  if length == 7 {
    let rem = (((length * 7) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 7) + 7) / 8);
  }
  tmp |= (input[7] - base) << 17;
  if length == 8 {
    let rem = (((length * 7) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 7) + 7) / 8);
  }
  unimplemented!()
}
pub fn unpack7_x(base: u32, input: &[u8], output: &mut [u32], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mask = 127;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[0] = base + ((tmp >> 0) & mask);
  if length == 1 { return (((length * 7) + 7) / 8); }
  output[1] = base + ((tmp >> 7) & mask);
  if length == 2 { return (((length * 7) + 7) / 8); }
  output[2] = base + ((tmp >> 14) & mask);
  if length == 3 { return (((length * 7) + 7) / 8); }
  output[3] = base + ((tmp >> 21) & mask);
  if length == 4 { return (((length * 7) + 7) / 8); }
  let mut tmp2 = tmp >> 28;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 7) << (7 - 3);
  output[4] = base + tmp2;
  if length == 5 { return (((length * 7) + 7) / 8); }
  output[5] = base + ((tmp >> 3) & mask);
  if length == 6 { return (((length * 7) + 7) / 8); }
  output[6] = base + ((tmp >> 10) & mask);
  if length == 7 { return (((length * 7) + 7) / 8); }
  output[7] = base + ((tmp >> 17) & mask);
  if length == 8 { return (((length * 7) + 7) / 8); }
  unimplemented!()
}
pub fn linsearch7_x(base: u32, input: &[u8], length: u32, value: u32, found: &mut i32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mut val = value - base;
  let mask = 127;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 0;
    return 0;
  }
  if length == 1 { return (((length * 7) + 7) / 8); }
  if ((tmp >> 7) & mask) == val {
    *found = 1;
    return 1;
  }
  if length == 2 { return (((length * 7) + 7) / 8); }
  if ((tmp >> 14) & mask) == val {
    *found = 2;
    return 2;
  }
  if length == 3 { return (((length * 7) + 7) / 8); }
  if ((tmp >> 21) & mask) == val {
    *found = 3;
    return 3;
  }
  if length == 4 { return (((length * 7) + 7) / 8); }
  let tmp2 = tmp >> 28;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 7) << (7 - 3)) == val {
    *found = 4;
    return 4;
  }
  if length == 5 { return (((length * 7) + 7) / 8); }
  if ((tmp >> 3) & mask) == val {
    *found = 5;
    return 5;
  }
  if length == 6 { return (((length * 7) + 7) / 8); }
  if ((tmp >> 10) & mask) == val {
    *found = 6;
    return 6;
  }
  if length == 7 { return (((length * 7) + 7) / 8); }
  if ((tmp >> 17) & mask) == val {
    *found = 7;
    return 7;
  }
  if length == 8 { return (((length * 7) + 7) / 8); }
  unimplemented!()
}
pub fn pack8_x(base: u32, input: &[u32], output: &mut [u8], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  tmp  = (input[0] - base) << 0;
  if length == 1 {
    let rem = (((length * 8) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 8) + 7) / 8);
  }
  tmp |= (input[1] - base) << 8;
  if length == 2 {
    let rem = (((length * 8) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 8) + 7) / 8);
  }
  tmp |= (input[2] - base) << 16;
  if length == 3 {
    let rem = (((length * 8) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 8) + 7) / 8);
  }
  tmp |= (input[3] - base) << 24;
  if length == 4 {
    let rem = (((length * 8) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 8) + 7) / 8);
  }
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) << 0;
  if length == 5 {
    let rem = (((length * 8) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 8) + 7) / 8);
  }
  tmp |= (input[5] - base) << 8;
  if length == 6 {
    let rem = (((length * 8) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 8) + 7) / 8);
  }
  tmp |= (input[6] - base) << 16;
  if length == 7 {
    let rem = (((length * 8) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 8) + 7) / 8);
  }
  tmp |= (input[7] - base) << 24;
  if length == 8 {
    let rem = (((length * 8) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 8) + 7) / 8);
  }
  unimplemented!()
}
pub fn unpack8_x(base: u32, input: &[u8], output: &mut [u32], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mask = 255;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[0] = base + ((tmp >> 0) & mask);
  if length == 1 { return (((length * 8) + 7) / 8); }
  output[1] = base + ((tmp >> 8) & mask);
  if length == 2 { return (((length * 8) + 7) / 8); }
  output[2] = base + ((tmp >> 16) & mask);
  if length == 3 { return (((length * 8) + 7) / 8); }
  output[3] = base + ((tmp >> 24) & mask);
  if length == 4 { return (((length * 8) + 7) / 8); }
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[4] = base + ((tmp >> 0) & mask);
  if length == 5 { return (((length * 8) + 7) / 8); }
  output[5] = base + ((tmp >> 8) & mask);
  if length == 6 { return (((length * 8) + 7) / 8); }
  output[6] = base + ((tmp >> 16) & mask);
  if length == 7 { return (((length * 8) + 7) / 8); }
  output[7] = base + ((tmp >> 24) & mask);
  if length == 8 { return (((length * 8) + 7) / 8); }
  unimplemented!()
}
pub fn linsearch8_x(base: u32, input: &[u8], length: u32, value: u32, found: &mut i32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mut val = value - base;
  let mask = 255;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 0;
    return 0;
  }
  if length == 1 { return (((length * 8) + 7) / 8); }
  if ((tmp >> 8) & mask) == val {
    *found = 1;
    return 1;
  }
  if length == 2 { return (((length * 8) + 7) / 8); }
  if ((tmp >> 16) & mask) == val {
    *found = 2;
    return 2;
  }
  if length == 3 { return (((length * 8) + 7) / 8); }
  if ((tmp >> 24) & mask) == val {
    *found = 3;
    return 3;
  }
  if length == 4 { return (((length * 8) + 7) / 8); }
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 4;
    return 4;
  }
  if length == 5 { return (((length * 8) + 7) / 8); }
  if ((tmp >> 8) & mask) == val {
    *found = 5;
    return 5;
  }
  if length == 6 { return (((length * 8) + 7) / 8); }
  if ((tmp >> 16) & mask) == val {
    *found = 6;
    return 6;
  }
  if length == 7 { return (((length * 8) + 7) / 8); }
  if ((tmp >> 24) & mask) == val {
    *found = 7;
    return 7;
  }
  if length == 8 { return (((length * 8) + 7) / 8); }
  unimplemented!()
}
pub fn pack9_x(base: u32, input: &[u32], output: &mut [u8], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  tmp  = (input[0] - base) << 0;
  if length == 1 {
    let rem = (((length * 9) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 9) + 7) / 8);
  }
  tmp |= (input[1] - base) << 9;
  if length == 2 {
    let rem = (((length * 9) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 9) + 7) / 8);
  }
  tmp |= (input[2] - base) << 18;
  if length == 3 {
    let rem = (((length * 9) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 9) + 7) / 8);
  }
  tmp |= (input[3] - base) << 27;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (9 - 4);
  if length == 4 {
    let rem = (((length * 9) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 9) + 7) / 8);
  }
  tmp |= (input[4] - base) << 4;
  if length == 5 {
    let rem = (((length * 9) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 9) + 7) / 8);
  }
  tmp |= (input[5] - base) << 13;
  if length == 6 {
    let rem = (((length * 9) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 9) + 7) / 8);
  }
  tmp |= (input[6] - base) << 22;
  if length == 7 {
    let rem = (((length * 9) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 9) + 7) / 8);
  }
  tmp |= (input[7] - base) << 31;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (9 - 8);
  if length == 8 {
    let rem = (((length * 9) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 9) + 7) / 8);
  }
  unimplemented!()
}
pub fn unpack9_x(base: u32, input: &[u8], output: &mut [u32], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mask = 511;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[0] = base + ((tmp >> 0) & mask);
  if length == 1 { return (((length * 9) + 7) / 8); }
  output[1] = base + ((tmp >> 9) & mask);
  if length == 2 { return (((length * 9) + 7) / 8); }
  output[2] = base + ((tmp >> 18) & mask);
  if length == 3 { return (((length * 9) + 7) / 8); }
  let mut tmp2 = tmp >> 27;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 15) << (9 - 4);
  output[3] = base + tmp2;
  if length == 4 { return (((length * 9) + 7) / 8); }
  output[4] = base + ((tmp >> 4) & mask);
  if length == 5 { return (((length * 9) + 7) / 8); }
  output[5] = base + ((tmp >> 13) & mask);
  if length == 6 { return (((length * 9) + 7) / 8); }
  output[6] = base + ((tmp >> 22) & mask);
  if length == 7 { return (((length * 9) + 7) / 8); }
  let mut tmp2 = tmp >> 31;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 255) << (9 - 8);
  output[7] = base + tmp2;
  if length == 8 { return (((length * 9) + 7) / 8); }
  unimplemented!()
}
pub fn linsearch9_x(base: u32, input: &[u8], length: u32, value: u32, found: &mut i32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mut val = value - base;
  let mask = 511;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 0;
    return 0;
  }
  if length == 1 { return (((length * 9) + 7) / 8); }
  if ((tmp >> 9) & mask) == val {
    *found = 1;
    return 1;
  }
  if length == 2 { return (((length * 9) + 7) / 8); }
  if ((tmp >> 18) & mask) == val {
    *found = 2;
    return 2;
  }
  if length == 3 { return (((length * 9) + 7) / 8); }
  let tmp2 = tmp >> 27;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 15) << (9 - 4)) == val {
    *found = 3;
    return 3;
  }
  if length == 4 { return (((length * 9) + 7) / 8); }
  if ((tmp >> 4) & mask) == val {
    *found = 4;
    return 4;
  }
  if length == 5 { return (((length * 9) + 7) / 8); }
  if ((tmp >> 13) & mask) == val {
    *found = 5;
    return 5;
  }
  if length == 6 { return (((length * 9) + 7) / 8); }
  if ((tmp >> 22) & mask) == val {
    *found = 6;
    return 6;
  }
  if length == 7 { return (((length * 9) + 7) / 8); }
  let tmp2 = tmp >> 31;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 255) << (9 - 8)) == val {
    *found = 7;
    return 7;
  }
  if length == 8 { return (((length * 9) + 7) / 8); }
  unimplemented!()
}
pub fn pack10_x(base: u32, input: &[u32], output: &mut [u8], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  tmp  = (input[0] - base) << 0;
  if length == 1 {
    let rem = (((length * 10) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 10) + 7) / 8);
  }
  tmp |= (input[1] - base) << 10;
  if length == 2 {
    let rem = (((length * 10) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 10) + 7) / 8);
  }
  tmp |= (input[2] - base) << 20;
  if length == 3 {
    let rem = (((length * 10) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 10) + 7) / 8);
  }
  tmp |= (input[3] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (10 - 8);
  if length == 4 {
    let rem = (((length * 10) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 10) + 7) / 8);
  }
  tmp |= (input[4] - base) << 8;
  if length == 5 {
    let rem = (((length * 10) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 10) + 7) / 8);
  }
  tmp |= (input[5] - base) << 18;
  if length == 6 {
    let rem = (((length * 10) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 10) + 7) / 8);
  }
  tmp |= (input[6] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (10 - 6);
  if length == 7 {
    let rem = (((length * 10) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 10) + 7) / 8);
  }
  tmp |= (input[7] - base) << 6;
  if length == 8 {
    let rem = (((length * 10) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 10) + 7) / 8);
  }
  unimplemented!()
}
pub fn unpack10_x(base: u32, input: &[u8], output: &mut [u32], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mask = 1023;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[0] = base + ((tmp >> 0) & mask);
  if length == 1 { return (((length * 10) + 7) / 8); }
  output[1] = base + ((tmp >> 10) & mask);
  if length == 2 { return (((length * 10) + 7) / 8); }
  output[2] = base + ((tmp >> 20) & mask);
  if length == 3 { return (((length * 10) + 7) / 8); }
  let mut tmp2 = tmp >> 30;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 255) << (10 - 8);
  output[3] = base + tmp2;
  if length == 4 { return (((length * 10) + 7) / 8); }
  output[4] = base + ((tmp >> 8) & mask);
  if length == 5 { return (((length * 10) + 7) / 8); }
  output[5] = base + ((tmp >> 18) & mask);
  if length == 6 { return (((length * 10) + 7) / 8); }
  let mut tmp2 = tmp >> 28;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 63) << (10 - 6);
  output[6] = base + tmp2;
  if length == 7 { return (((length * 10) + 7) / 8); }
  output[7] = base + ((tmp >> 6) & mask);
  if length == 8 { return (((length * 10) + 7) / 8); }
  unimplemented!()
}
pub fn linsearch10_x(base: u32, input: &[u8], length: u32, value: u32, found: &mut i32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mut val = value - base;
  let mask = 1023;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 0;
    return 0;
  }
  if length == 1 { return (((length * 10) + 7) / 8); }
  if ((tmp >> 10) & mask) == val {
    *found = 1;
    return 1;
  }
  if length == 2 { return (((length * 10) + 7) / 8); }
  if ((tmp >> 20) & mask) == val {
    *found = 2;
    return 2;
  }
  if length == 3 { return (((length * 10) + 7) / 8); }
  let tmp2 = tmp >> 30;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 255) << (10 - 8)) == val {
    *found = 3;
    return 3;
  }
  if length == 4 { return (((length * 10) + 7) / 8); }
  if ((tmp >> 8) & mask) == val {
    *found = 4;
    return 4;
  }
  if length == 5 { return (((length * 10) + 7) / 8); }
  if ((tmp >> 18) & mask) == val {
    *found = 5;
    return 5;
  }
  if length == 6 { return (((length * 10) + 7) / 8); }
  let tmp2 = tmp >> 28;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 63) << (10 - 6)) == val {
    *found = 6;
    return 6;
  }
  if length == 7 { return (((length * 10) + 7) / 8); }
  if ((tmp >> 6) & mask) == val {
    *found = 7;
    return 7;
  }
  if length == 8 { return (((length * 10) + 7) / 8); }
  unimplemented!()
}
pub fn pack11_x(base: u32, input: &[u32], output: &mut [u8], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  tmp  = (input[0] - base) << 0;
  if length == 1 {
    let rem = (((length * 11) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 11) + 7) / 8);
  }
  tmp |= (input[1] - base) << 11;
  if length == 2 {
    let rem = (((length * 11) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 11) + 7) / 8);
  }
  tmp |= (input[2] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (11 - 1);
  if length == 3 {
    let rem = (((length * 11) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 11) + 7) / 8);
  }
  tmp |= (input[3] - base) << 1;
  if length == 4 {
    let rem = (((length * 11) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 11) + 7) / 8);
  }
  tmp |= (input[4] - base) << 12;
  if length == 5 {
    let rem = (((length * 11) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 11) + 7) / 8);
  }
  tmp |= (input[5] - base) << 23;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (11 - 2);
  if length == 6 {
    let rem = (((length * 11) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 11) + 7) / 8);
  }
  tmp |= (input[6] - base) << 2;
  if length == 7 {
    let rem = (((length * 11) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 11) + 7) / 8);
  }
  tmp |= (input[7] - base) << 13;
  if length == 8 {
    let rem = (((length * 11) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 11) + 7) / 8);
  }
  unimplemented!()
}
pub fn unpack11_x(base: u32, input: &[u8], output: &mut [u32], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mask = 2047;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[0] = base + ((tmp >> 0) & mask);
  if length == 1 { return (((length * 11) + 7) / 8); }
  output[1] = base + ((tmp >> 11) & mask);
  if length == 2 { return (((length * 11) + 7) / 8); }
  let mut tmp2 = tmp >> 22;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 1) << (11 - 1);
  output[2] = base + tmp2;
  if length == 3 { return (((length * 11) + 7) / 8); }
  output[3] = base + ((tmp >> 1) & mask);
  if length == 4 { return (((length * 11) + 7) / 8); }
  output[4] = base + ((tmp >> 12) & mask);
  if length == 5 { return (((length * 11) + 7) / 8); }
  let mut tmp2 = tmp >> 23;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 3) << (11 - 2);
  output[5] = base + tmp2;
  if length == 6 { return (((length * 11) + 7) / 8); }
  output[6] = base + ((tmp >> 2) & mask);
  if length == 7 { return (((length * 11) + 7) / 8); }
  output[7] = base + ((tmp >> 13) & mask);
  if length == 8 { return (((length * 11) + 7) / 8); }
  unimplemented!()
}
pub fn linsearch11_x(base: u32, input: &[u8], length: u32, value: u32, found: &mut i32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mut val = value - base;
  let mask = 2047;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 0;
    return 0;
  }
  if length == 1 { return (((length * 11) + 7) / 8); }
  if ((tmp >> 11) & mask) == val {
    *found = 1;
    return 1;
  }
  if length == 2 { return (((length * 11) + 7) / 8); }
  let tmp2 = tmp >> 22;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 1) << (11 - 1)) == val {
    *found = 2;
    return 2;
  }
  if length == 3 { return (((length * 11) + 7) / 8); }
  if ((tmp >> 1) & mask) == val {
    *found = 3;
    return 3;
  }
  if length == 4 { return (((length * 11) + 7) / 8); }
  if ((tmp >> 12) & mask) == val {
    *found = 4;
    return 4;
  }
  if length == 5 { return (((length * 11) + 7) / 8); }
  let tmp2 = tmp >> 23;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 3) << (11 - 2)) == val {
    *found = 5;
    return 5;
  }
  if length == 6 { return (((length * 11) + 7) / 8); }
  if ((tmp >> 2) & mask) == val {
    *found = 6;
    return 6;
  }
  if length == 7 { return (((length * 11) + 7) / 8); }
  if ((tmp >> 13) & mask) == val {
    *found = 7;
    return 7;
  }
  if length == 8 { return (((length * 11) + 7) / 8); }
  unimplemented!()
}
pub fn pack12_x(base: u32, input: &[u32], output: &mut [u8], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  tmp  = (input[0] - base) << 0;
  if length == 1 {
    let rem = (((length * 12) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 12) + 7) / 8);
  }
  tmp |= (input[1] - base) << 12;
  if length == 2 {
    let rem = (((length * 12) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 12) + 7) / 8);
  }
  tmp |= (input[2] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (12 - 4);
  if length == 3 {
    let rem = (((length * 12) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 12) + 7) / 8);
  }
  tmp |= (input[3] - base) << 4;
  if length == 4 {
    let rem = (((length * 12) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 12) + 7) / 8);
  }
  tmp |= (input[4] - base) << 16;
  if length == 5 {
    let rem = (((length * 12) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 12) + 7) / 8);
  }
  tmp |= (input[5] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (12 - 8);
  if length == 6 {
    let rem = (((length * 12) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 12) + 7) / 8);
  }
  tmp |= (input[6] - base) << 8;
  if length == 7 {
    let rem = (((length * 12) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 12) + 7) / 8);
  }
  tmp |= (input[7] - base) << 20;
  if length == 8 {
    let rem = (((length * 12) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 12) + 7) / 8);
  }
  unimplemented!()
}
pub fn unpack12_x(base: u32, input: &[u8], output: &mut [u32], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mask = 4095;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[0] = base + ((tmp >> 0) & mask);
  if length == 1 { return (((length * 12) + 7) / 8); }
  output[1] = base + ((tmp >> 12) & mask);
  if length == 2 { return (((length * 12) + 7) / 8); }
  let mut tmp2 = tmp >> 24;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 15) << (12 - 4);
  output[2] = base + tmp2;
  if length == 3 { return (((length * 12) + 7) / 8); }
  output[3] = base + ((tmp >> 4) & mask);
  if length == 4 { return (((length * 12) + 7) / 8); }
  output[4] = base + ((tmp >> 16) & mask);
  if length == 5 { return (((length * 12) + 7) / 8); }
  let mut tmp2 = tmp >> 28;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 255) << (12 - 8);
  output[5] = base + tmp2;
  if length == 6 { return (((length * 12) + 7) / 8); }
  output[6] = base + ((tmp >> 8) & mask);
  if length == 7 { return (((length * 12) + 7) / 8); }
  output[7] = base + ((tmp >> 20) & mask);
  if length == 8 { return (((length * 12) + 7) / 8); }
  unimplemented!()
}
pub fn linsearch12_x(base: u32, input: &[u8], length: u32, value: u32, found: &mut i32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mut val = value - base;
  let mask = 4095;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 0;
    return 0;
  }
  if length == 1 { return (((length * 12) + 7) / 8); }
  if ((tmp >> 12) & mask) == val {
    *found = 1;
    return 1;
  }
  if length == 2 { return (((length * 12) + 7) / 8); }
  let tmp2 = tmp >> 24;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 15) << (12 - 4)) == val {
    *found = 2;
    return 2;
  }
  if length == 3 { return (((length * 12) + 7) / 8); }
  if ((tmp >> 4) & mask) == val {
    *found = 3;
    return 3;
  }
  if length == 4 { return (((length * 12) + 7) / 8); }
  if ((tmp >> 16) & mask) == val {
    *found = 4;
    return 4;
  }
  if length == 5 { return (((length * 12) + 7) / 8); }
  let tmp2 = tmp >> 28;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 255) << (12 - 8)) == val {
    *found = 5;
    return 5;
  }
  if length == 6 { return (((length * 12) + 7) / 8); }
  if ((tmp >> 8) & mask) == val {
    *found = 6;
    return 6;
  }
  if length == 7 { return (((length * 12) + 7) / 8); }
  if ((tmp >> 20) & mask) == val {
    *found = 7;
    return 7;
  }
  if length == 8 { return (((length * 12) + 7) / 8); }
  unimplemented!()
}
pub fn pack13_x(base: u32, input: &[u32], output: &mut [u8], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  tmp  = (input[0] - base) << 0;
  if length == 1 {
    let rem = (((length * 13) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 13) + 7) / 8);
  }
  tmp |= (input[1] - base) << 13;
  if length == 2 {
    let rem = (((length * 13) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 13) + 7) / 8);
  }
  tmp |= (input[2] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (13 - 7);
  if length == 3 {
    let rem = (((length * 13) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 13) + 7) / 8);
  }
  tmp |= (input[3] - base) << 7;
  if length == 4 {
    let rem = (((length * 13) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 13) + 7) / 8);
  }
  tmp |= (input[4] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (13 - 1);
  if length == 5 {
    let rem = (((length * 13) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 13) + 7) / 8);
  }
  tmp |= (input[5] - base) << 1;
  if length == 6 {
    let rem = (((length * 13) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 13) + 7) / 8);
  }
  tmp |= (input[6] - base) << 14;
  if length == 7 {
    let rem = (((length * 13) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 13) + 7) / 8);
  }
  tmp |= (input[7] - base) << 27;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (13 - 8);
  if length == 8 {
    let rem = (((length * 13) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 13) + 7) / 8);
  }
  unimplemented!()
}
pub fn unpack13_x(base: u32, input: &[u8], output: &mut [u32], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mask = 8191;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[0] = base + ((tmp >> 0) & mask);
  if length == 1 { return (((length * 13) + 7) / 8); }
  output[1] = base + ((tmp >> 13) & mask);
  if length == 2 { return (((length * 13) + 7) / 8); }
  let mut tmp2 = tmp >> 26;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 127) << (13 - 7);
  output[2] = base + tmp2;
  if length == 3 { return (((length * 13) + 7) / 8); }
  output[3] = base + ((tmp >> 7) & mask);
  if length == 4 { return (((length * 13) + 7) / 8); }
  let mut tmp2 = tmp >> 20;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 1) << (13 - 1);
  output[4] = base + tmp2;
  if length == 5 { return (((length * 13) + 7) / 8); }
  output[5] = base + ((tmp >> 1) & mask);
  if length == 6 { return (((length * 13) + 7) / 8); }
  output[6] = base + ((tmp >> 14) & mask);
  if length == 7 { return (((length * 13) + 7) / 8); }
  let mut tmp2 = tmp >> 27;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 255) << (13 - 8);
  output[7] = base + tmp2;
  if length == 8 { return (((length * 13) + 7) / 8); }
  unimplemented!()
}
pub fn linsearch13_x(base: u32, input: &[u8], length: u32, value: u32, found: &mut i32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mut val = value - base;
  let mask = 8191;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 0;
    return 0;
  }
  if length == 1 { return (((length * 13) + 7) / 8); }
  if ((tmp >> 13) & mask) == val {
    *found = 1;
    return 1;
  }
  if length == 2 { return (((length * 13) + 7) / 8); }
  let tmp2 = tmp >> 26;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 127) << (13 - 7)) == val {
    *found = 2;
    return 2;
  }
  if length == 3 { return (((length * 13) + 7) / 8); }
  if ((tmp >> 7) & mask) == val {
    *found = 3;
    return 3;
  }
  if length == 4 { return (((length * 13) + 7) / 8); }
  let tmp2 = tmp >> 20;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 1) << (13 - 1)) == val {
    *found = 4;
    return 4;
  }
  if length == 5 { return (((length * 13) + 7) / 8); }
  if ((tmp >> 1) & mask) == val {
    *found = 5;
    return 5;
  }
  if length == 6 { return (((length * 13) + 7) / 8); }
  if ((tmp >> 14) & mask) == val {
    *found = 6;
    return 6;
  }
  if length == 7 { return (((length * 13) + 7) / 8); }
  let tmp2 = tmp >> 27;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 255) << (13 - 8)) == val {
    *found = 7;
    return 7;
  }
  if length == 8 { return (((length * 13) + 7) / 8); }
  unimplemented!()
}
pub fn pack14_x(base: u32, input: &[u32], output: &mut [u8], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  tmp  = (input[0] - base) << 0;
  if length == 1 {
    let rem = (((length * 14) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 14) + 7) / 8);
  }
  tmp |= (input[1] - base) << 14;
  if length == 2 {
    let rem = (((length * 14) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 14) + 7) / 8);
  }
  tmp |= (input[2] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (14 - 10);
  if length == 3 {
    let rem = (((length * 14) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 14) + 7) / 8);
  }
  tmp |= (input[3] - base) << 10;
  if length == 4 {
    let rem = (((length * 14) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 14) + 7) / 8);
  }
  tmp |= (input[4] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (14 - 6);
  if length == 5 {
    let rem = (((length * 14) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 14) + 7) / 8);
  }
  tmp |= (input[5] - base) << 6;
  if length == 6 {
    let rem = (((length * 14) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 14) + 7) / 8);
  }
  tmp |= (input[6] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (14 - 2);
  if length == 7 {
    let rem = (((length * 14) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 14) + 7) / 8);
  }
  tmp |= (input[7] - base) << 2;
  if length == 8 {
    let rem = (((length * 14) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 14) + 7) / 8);
  }
  unimplemented!()
}
pub fn unpack14_x(base: u32, input: &[u8], output: &mut [u32], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mask = 16383;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[0] = base + ((tmp >> 0) & mask);
  if length == 1 { return (((length * 14) + 7) / 8); }
  output[1] = base + ((tmp >> 14) & mask);
  if length == 2 { return (((length * 14) + 7) / 8); }
  let mut tmp2 = tmp >> 28;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 1023) << (14 - 10);
  output[2] = base + tmp2;
  if length == 3 { return (((length * 14) + 7) / 8); }
  output[3] = base + ((tmp >> 10) & mask);
  if length == 4 { return (((length * 14) + 7) / 8); }
  let mut tmp2 = tmp >> 24;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 63) << (14 - 6);
  output[4] = base + tmp2;
  if length == 5 { return (((length * 14) + 7) / 8); }
  output[5] = base + ((tmp >> 6) & mask);
  if length == 6 { return (((length * 14) + 7) / 8); }
  let mut tmp2 = tmp >> 20;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 3) << (14 - 2);
  output[6] = base + tmp2;
  if length == 7 { return (((length * 14) + 7) / 8); }
  output[7] = base + ((tmp >> 2) & mask);
  if length == 8 { return (((length * 14) + 7) / 8); }
  unimplemented!()
}
pub fn linsearch14_x(base: u32, input: &[u8], length: u32, value: u32, found: &mut i32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mut val = value - base;
  let mask = 16383;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 0;
    return 0;
  }
  if length == 1 { return (((length * 14) + 7) / 8); }
  if ((tmp >> 14) & mask) == val {
    *found = 1;
    return 1;
  }
  if length == 2 { return (((length * 14) + 7) / 8); }
  let tmp2 = tmp >> 28;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 1023) << (14 - 10)) == val {
    *found = 2;
    return 2;
  }
  if length == 3 { return (((length * 14) + 7) / 8); }
  if ((tmp >> 10) & mask) == val {
    *found = 3;
    return 3;
  }
  if length == 4 { return (((length * 14) + 7) / 8); }
  let tmp2 = tmp >> 24;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 63) << (14 - 6)) == val {
    *found = 4;
    return 4;
  }
  if length == 5 { return (((length * 14) + 7) / 8); }
  if ((tmp >> 6) & mask) == val {
    *found = 5;
    return 5;
  }
  if length == 6 { return (((length * 14) + 7) / 8); }
  let tmp2 = tmp >> 20;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 3) << (14 - 2)) == val {
    *found = 6;
    return 6;
  }
  if length == 7 { return (((length * 14) + 7) / 8); }
  if ((tmp >> 2) & mask) == val {
    *found = 7;
    return 7;
  }
  if length == 8 { return (((length * 14) + 7) / 8); }
  unimplemented!()
}
pub fn pack15_x(base: u32, input: &[u32], output: &mut [u8], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  tmp  = (input[0] - base) << 0;
  if length == 1 {
    let rem = (((length * 15) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 15) + 7) / 8);
  }
  tmp |= (input[1] - base) << 15;
  if length == 2 {
    let rem = (((length * 15) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 15) + 7) / 8);
  }
  tmp |= (input[2] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (15 - 13);
  if length == 3 {
    let rem = (((length * 15) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 15) + 7) / 8);
  }
  tmp |= (input[3] - base) << 13;
  if length == 4 {
    let rem = (((length * 15) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 15) + 7) / 8);
  }
  tmp |= (input[4] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (15 - 11);
  if length == 5 {
    let rem = (((length * 15) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 15) + 7) / 8);
  }
  tmp |= (input[5] - base) << 11;
  if length == 6 {
    let rem = (((length * 15) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 15) + 7) / 8);
  }
  tmp |= (input[6] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (15 - 9);
  if length == 7 {
    let rem = (((length * 15) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 15) + 7) / 8);
  }
  tmp |= (input[7] - base) << 9;
  if length == 8 {
    let rem = (((length * 15) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 15) + 7) / 8);
  }
  unimplemented!()
}
pub fn unpack15_x(base: u32, input: &[u8], output: &mut [u32], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mask = 32767;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[0] = base + ((tmp >> 0) & mask);
  if length == 1 { return (((length * 15) + 7) / 8); }
  output[1] = base + ((tmp >> 15) & mask);
  if length == 2 { return (((length * 15) + 7) / 8); }
  let mut tmp2 = tmp >> 30;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 8191) << (15 - 13);
  output[2] = base + tmp2;
  if length == 3 { return (((length * 15) + 7) / 8); }
  output[3] = base + ((tmp >> 13) & mask);
  if length == 4 { return (((length * 15) + 7) / 8); }
  let mut tmp2 = tmp >> 28;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 2047) << (15 - 11);
  output[4] = base + tmp2;
  if length == 5 { return (((length * 15) + 7) / 8); }
  output[5] = base + ((tmp >> 11) & mask);
  if length == 6 { return (((length * 15) + 7) / 8); }
  let mut tmp2 = tmp >> 26;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 511) << (15 - 9);
  output[6] = base + tmp2;
  if length == 7 { return (((length * 15) + 7) / 8); }
  output[7] = base + ((tmp >> 9) & mask);
  if length == 8 { return (((length * 15) + 7) / 8); }
  unimplemented!()
}
pub fn linsearch15_x(base: u32, input: &[u8], length: u32, value: u32, found: &mut i32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mut val = value - base;
  let mask = 32767;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 0;
    return 0;
  }
  if length == 1 { return (((length * 15) + 7) / 8); }
  if ((tmp >> 15) & mask) == val {
    *found = 1;
    return 1;
  }
  if length == 2 { return (((length * 15) + 7) / 8); }
  let tmp2 = tmp >> 30;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 8191) << (15 - 13)) == val {
    *found = 2;
    return 2;
  }
  if length == 3 { return (((length * 15) + 7) / 8); }
  if ((tmp >> 13) & mask) == val {
    *found = 3;
    return 3;
  }
  if length == 4 { return (((length * 15) + 7) / 8); }
  let tmp2 = tmp >> 28;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 2047) << (15 - 11)) == val {
    *found = 4;
    return 4;
  }
  if length == 5 { return (((length * 15) + 7) / 8); }
  if ((tmp >> 11) & mask) == val {
    *found = 5;
    return 5;
  }
  if length == 6 { return (((length * 15) + 7) / 8); }
  let tmp2 = tmp >> 26;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 511) << (15 - 9)) == val {
    *found = 6;
    return 6;
  }
  if length == 7 { return (((length * 15) + 7) / 8); }
  if ((tmp >> 9) & mask) == val {
    *found = 7;
    return 7;
  }
  if length == 8 { return (((length * 15) + 7) / 8); }
  unimplemented!()
}
pub fn pack16_x(base: u32, input: &[u32], output: &mut [u8], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  tmp  = (input[0] - base) << 0;
  if length == 1 {
    let rem = (((length * 16) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 16) + 7) / 8);
  }
  tmp |= (input[1] - base) << 16;
  if length == 2 {
    let rem = (((length * 16) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 16) + 7) / 8);
  }
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) << 0;
  if length == 3 {
    let rem = (((length * 16) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 16) + 7) / 8);
  }
  tmp |= (input[3] - base) << 16;
  if length == 4 {
    let rem = (((length * 16) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 16) + 7) / 8);
  }
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) << 0;
  if length == 5 {
    let rem = (((length * 16) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 16) + 7) / 8);
  }
  tmp |= (input[5] - base) << 16;
  if length == 6 {
    let rem = (((length * 16) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 16) + 7) / 8);
  }
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) << 0;
  if length == 7 {
    let rem = (((length * 16) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 16) + 7) / 8);
  }
  tmp |= (input[7] - base) << 16;
  if length == 8 {
    let rem = (((length * 16) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 16) + 7) / 8);
  }
  unimplemented!()
}
pub fn unpack16_x(base: u32, input: &[u8], output: &mut [u32], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mask = 65535;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[0] = base + ((tmp >> 0) & mask);
  if length == 1 { return (((length * 16) + 7) / 8); }
  output[1] = base + ((tmp >> 16) & mask);
  if length == 2 { return (((length * 16) + 7) / 8); }
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[2] = base + ((tmp >> 0) & mask);
  if length == 3 { return (((length * 16) + 7) / 8); }
  output[3] = base + ((tmp >> 16) & mask);
  if length == 4 { return (((length * 16) + 7) / 8); }
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[4] = base + ((tmp >> 0) & mask);
  if length == 5 { return (((length * 16) + 7) / 8); }
  output[5] = base + ((tmp >> 16) & mask);
  if length == 6 { return (((length * 16) + 7) / 8); }
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[6] = base + ((tmp >> 0) & mask);
  if length == 7 { return (((length * 16) + 7) / 8); }
  output[7] = base + ((tmp >> 16) & mask);
  if length == 8 { return (((length * 16) + 7) / 8); }
  unimplemented!()
}
pub fn linsearch16_x(base: u32, input: &[u8], length: u32, value: u32, found: &mut i32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mut val = value - base;
  let mask = 65535;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 0;
    return 0;
  }
  if length == 1 { return (((length * 16) + 7) / 8); }
  if ((tmp >> 16) & mask) == val {
    *found = 1;
    return 1;
  }
  if length == 2 { return (((length * 16) + 7) / 8); }
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 2;
    return 2;
  }
  if length == 3 { return (((length * 16) + 7) / 8); }
  if ((tmp >> 16) & mask) == val {
    *found = 3;
    return 3;
  }
  if length == 4 { return (((length * 16) + 7) / 8); }
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 4;
    return 4;
  }
  if length == 5 { return (((length * 16) + 7) / 8); }
  if ((tmp >> 16) & mask) == val {
    *found = 5;
    return 5;
  }
  if length == 6 { return (((length * 16) + 7) / 8); }
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 6;
    return 6;
  }
  if length == 7 { return (((length * 16) + 7) / 8); }
  if ((tmp >> 16) & mask) == val {
    *found = 7;
    return 7;
  }
  if length == 8 { return (((length * 16) + 7) / 8); }
  unimplemented!()
}
pub fn pack17_x(base: u32, input: &[u32], output: &mut [u8], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  tmp  = (input[0] - base) << 0;
  if length == 1 {
    let rem = (((length * 17) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 17) + 7) / 8);
  }
  tmp |= (input[1] - base) << 17;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (17 - 2);
  if length == 2 {
    let rem = (((length * 17) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 17) + 7) / 8);
  }
  tmp |= (input[2] - base) << 2;
  if length == 3 {
    let rem = (((length * 17) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 17) + 7) / 8);
  }
  tmp |= (input[3] - base) << 19;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (17 - 4);
  if length == 4 {
    let rem = (((length * 17) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 17) + 7) / 8);
  }
  tmp |= (input[4] - base) << 4;
  if length == 5 {
    let rem = (((length * 17) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 17) + 7) / 8);
  }
  tmp |= (input[5] - base) << 21;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (17 - 6);
  if length == 6 {
    let rem = (((length * 17) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 17) + 7) / 8);
  }
  tmp |= (input[6] - base) << 6;
  if length == 7 {
    let rem = (((length * 17) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 17) + 7) / 8);
  }
  tmp |= (input[7] - base) << 23;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (17 - 8);
  if length == 8 {
    let rem = (((length * 17) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 17) + 7) / 8);
  }
  unimplemented!()
}
pub fn unpack17_x(base: u32, input: &[u8], output: &mut [u32], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mask = 131071;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[0] = base + ((tmp >> 0) & mask);
  if length == 1 { return (((length * 17) + 7) / 8); }
  let mut tmp2 = tmp >> 17;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 3) << (17 - 2);
  output[1] = base + tmp2;
  if length == 2 { return (((length * 17) + 7) / 8); }
  output[2] = base + ((tmp >> 2) & mask);
  if length == 3 { return (((length * 17) + 7) / 8); }
  let mut tmp2 = tmp >> 19;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 15) << (17 - 4);
  output[3] = base + tmp2;
  if length == 4 { return (((length * 17) + 7) / 8); }
  output[4] = base + ((tmp >> 4) & mask);
  if length == 5 { return (((length * 17) + 7) / 8); }
  let mut tmp2 = tmp >> 21;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 63) << (17 - 6);
  output[5] = base + tmp2;
  if length == 6 { return (((length * 17) + 7) / 8); }
  output[6] = base + ((tmp >> 6) & mask);
  if length == 7 { return (((length * 17) + 7) / 8); }
  let mut tmp2 = tmp >> 23;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 255) << (17 - 8);
  output[7] = base + tmp2;
  if length == 8 { return (((length * 17) + 7) / 8); }
  unimplemented!()
}
pub fn linsearch17_x(base: u32, input: &[u8], length: u32, value: u32, found: &mut i32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mut val = value - base;
  let mask = 131071;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 0;
    return 0;
  }
  if length == 1 { return (((length * 17) + 7) / 8); }
  let tmp2 = tmp >> 17;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 3) << (17 - 2)) == val {
    *found = 1;
    return 1;
  }
  if length == 2 { return (((length * 17) + 7) / 8); }
  if ((tmp >> 2) & mask) == val {
    *found = 2;
    return 2;
  }
  if length == 3 { return (((length * 17) + 7) / 8); }
  let tmp2 = tmp >> 19;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 15) << (17 - 4)) == val {
    *found = 3;
    return 3;
  }
  if length == 4 { return (((length * 17) + 7) / 8); }
  if ((tmp >> 4) & mask) == val {
    *found = 4;
    return 4;
  }
  if length == 5 { return (((length * 17) + 7) / 8); }
  let tmp2 = tmp >> 21;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 63) << (17 - 6)) == val {
    *found = 5;
    return 5;
  }
  if length == 6 { return (((length * 17) + 7) / 8); }
  if ((tmp >> 6) & mask) == val {
    *found = 6;
    return 6;
  }
  if length == 7 { return (((length * 17) + 7) / 8); }
  let tmp2 = tmp >> 23;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 255) << (17 - 8)) == val {
    *found = 7;
    return 7;
  }
  if length == 8 { return (((length * 17) + 7) / 8); }
  unimplemented!()
}
pub fn pack18_x(base: u32, input: &[u32], output: &mut [u8], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  tmp  = (input[0] - base) << 0;
  if length == 1 {
    let rem = (((length * 18) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 18) + 7) / 8);
  }
  tmp |= (input[1] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (18 - 4);
  if length == 2 {
    let rem = (((length * 18) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 18) + 7) / 8);
  }
  tmp |= (input[2] - base) << 4;
  if length == 3 {
    let rem = (((length * 18) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 18) + 7) / 8);
  }
  tmp |= (input[3] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (18 - 8);
  if length == 4 {
    let rem = (((length * 18) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 18) + 7) / 8);
  }
  tmp |= (input[4] - base) << 8;
  if length == 5 {
    let rem = (((length * 18) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 18) + 7) / 8);
  }
  tmp |= (input[5] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (18 - 12);
  if length == 6 {
    let rem = (((length * 18) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 18) + 7) / 8);
  }
  tmp |= (input[6] - base) << 12;
  if length == 7 {
    let rem = (((length * 18) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 18) + 7) / 8);
  }
  tmp |= (input[7] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (18 - 16);
  if length == 8 {
    let rem = (((length * 18) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 18) + 7) / 8);
  }
  unimplemented!()
}
pub fn unpack18_x(base: u32, input: &[u8], output: &mut [u32], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mask = 262143;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[0] = base + ((tmp >> 0) & mask);
  if length == 1 { return (((length * 18) + 7) / 8); }
  let mut tmp2 = tmp >> 18;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 15) << (18 - 4);
  output[1] = base + tmp2;
  if length == 2 { return (((length * 18) + 7) / 8); }
  output[2] = base + ((tmp >> 4) & mask);
  if length == 3 { return (((length * 18) + 7) / 8); }
  let mut tmp2 = tmp >> 22;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 255) << (18 - 8);
  output[3] = base + tmp2;
  if length == 4 { return (((length * 18) + 7) / 8); }
  output[4] = base + ((tmp >> 8) & mask);
  if length == 5 { return (((length * 18) + 7) / 8); }
  let mut tmp2 = tmp >> 26;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 4095) << (18 - 12);
  output[5] = base + tmp2;
  if length == 6 { return (((length * 18) + 7) / 8); }
  output[6] = base + ((tmp >> 12) & mask);
  if length == 7 { return (((length * 18) + 7) / 8); }
  let mut tmp2 = tmp >> 30;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 65535) << (18 - 16);
  output[7] = base + tmp2;
  if length == 8 { return (((length * 18) + 7) / 8); }
  unimplemented!()
}
pub fn linsearch18_x(base: u32, input: &[u8], length: u32, value: u32, found: &mut i32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mut val = value - base;
  let mask = 262143;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 0;
    return 0;
  }
  if length == 1 { return (((length * 18) + 7) / 8); }
  let tmp2 = tmp >> 18;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 15) << (18 - 4)) == val {
    *found = 1;
    return 1;
  }
  if length == 2 { return (((length * 18) + 7) / 8); }
  if ((tmp >> 4) & mask) == val {
    *found = 2;
    return 2;
  }
  if length == 3 { return (((length * 18) + 7) / 8); }
  let tmp2 = tmp >> 22;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 255) << (18 - 8)) == val {
    *found = 3;
    return 3;
  }
  if length == 4 { return (((length * 18) + 7) / 8); }
  if ((tmp >> 8) & mask) == val {
    *found = 4;
    return 4;
  }
  if length == 5 { return (((length * 18) + 7) / 8); }
  let tmp2 = tmp >> 26;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 4095) << (18 - 12)) == val {
    *found = 5;
    return 5;
  }
  if length == 6 { return (((length * 18) + 7) / 8); }
  if ((tmp >> 12) & mask) == val {
    *found = 6;
    return 6;
  }
  if length == 7 { return (((length * 18) + 7) / 8); }
  let tmp2 = tmp >> 30;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 65535) << (18 - 16)) == val {
    *found = 7;
    return 7;
  }
  if length == 8 { return (((length * 18) + 7) / 8); }
  unimplemented!()
}
pub fn pack19_x(base: u32, input: &[u32], output: &mut [u8], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  tmp  = (input[0] - base) << 0;
  if length == 1 {
    let rem = (((length * 19) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 19) + 7) / 8);
  }
  tmp |= (input[1] - base) << 19;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (19 - 6);
  if length == 2 {
    let rem = (((length * 19) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 19) + 7) / 8);
  }
  tmp |= (input[2] - base) << 6;
  if length == 3 {
    let rem = (((length * 19) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 19) + 7) / 8);
  }
  tmp |= (input[3] - base) << 25;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (19 - 12);
  if length == 4 {
    let rem = (((length * 19) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 19) + 7) / 8);
  }
  tmp |= (input[4] - base) << 12;
  if length == 5 {
    let rem = (((length * 19) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 19) + 7) / 8);
  }
  tmp |= (input[5] - base) << 31;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (19 - 18);
  if length == 6 {
    let rem = (((length * 19) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 19) + 7) / 8);
  }
  tmp |= (input[6] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (19 - 5);
  if length == 7 {
    let rem = (((length * 19) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 19) + 7) / 8);
  }
  tmp |= (input[7] - base) << 5;
  if length == 8 {
    let rem = (((length * 19) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 19) + 7) / 8);
  }
  unimplemented!()
}
pub fn unpack19_x(base: u32, input: &[u8], output: &mut [u32], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mask = 524287;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[0] = base + ((tmp >> 0) & mask);
  if length == 1 { return (((length * 19) + 7) / 8); }
  let mut tmp2 = tmp >> 19;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 63) << (19 - 6);
  output[1] = base + tmp2;
  if length == 2 { return (((length * 19) + 7) / 8); }
  output[2] = base + ((tmp >> 6) & mask);
  if length == 3 { return (((length * 19) + 7) / 8); }
  let mut tmp2 = tmp >> 25;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 4095) << (19 - 12);
  output[3] = base + tmp2;
  if length == 4 { return (((length * 19) + 7) / 8); }
  output[4] = base + ((tmp >> 12) & mask);
  if length == 5 { return (((length * 19) + 7) / 8); }
  let mut tmp2 = tmp >> 31;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 262143) << (19 - 18);
  output[5] = base + tmp2;
  if length == 6 { return (((length * 19) + 7) / 8); }
  let mut tmp2 = tmp >> 18;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 31) << (19 - 5);
  output[6] = base + tmp2;
  if length == 7 { return (((length * 19) + 7) / 8); }
  output[7] = base + ((tmp >> 5) & mask);
  if length == 8 { return (((length * 19) + 7) / 8); }
  unimplemented!()
}
pub fn linsearch19_x(base: u32, input: &[u8], length: u32, value: u32, found: &mut i32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mut val = value - base;
  let mask = 524287;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 0;
    return 0;
  }
  if length == 1 { return (((length * 19) + 7) / 8); }
  let tmp2 = tmp >> 19;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 63) << (19 - 6)) == val {
    *found = 1;
    return 1;
  }
  if length == 2 { return (((length * 19) + 7) / 8); }
  if ((tmp >> 6) & mask) == val {
    *found = 2;
    return 2;
  }
  if length == 3 { return (((length * 19) + 7) / 8); }
  let tmp2 = tmp >> 25;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 4095) << (19 - 12)) == val {
    *found = 3;
    return 3;
  }
  if length == 4 { return (((length * 19) + 7) / 8); }
  if ((tmp >> 12) & mask) == val {
    *found = 4;
    return 4;
  }
  if length == 5 { return (((length * 19) + 7) / 8); }
  let tmp2 = tmp >> 31;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 262143) << (19 - 18)) == val {
    *found = 5;
    return 5;
  }
  if length == 6 { return (((length * 19) + 7) / 8); }
  let tmp2 = tmp >> 18;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 31) << (19 - 5)) == val {
    *found = 6;
    return 6;
  }
  if length == 7 { return (((length * 19) + 7) / 8); }
  if ((tmp >> 5) & mask) == val {
    *found = 7;
    return 7;
  }
  if length == 8 { return (((length * 19) + 7) / 8); }
  unimplemented!()
}
pub fn pack20_x(base: u32, input: &[u32], output: &mut [u8], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  tmp  = (input[0] - base) << 0;
  if length == 1 {
    let rem = (((length * 20) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 20) + 7) / 8);
  }
  tmp |= (input[1] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (20 - 8);
  if length == 2 {
    let rem = (((length * 20) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 20) + 7) / 8);
  }
  tmp |= (input[2] - base) << 8;
  if length == 3 {
    let rem = (((length * 20) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 20) + 7) / 8);
  }
  tmp |= (input[3] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (20 - 16);
  if length == 4 {
    let rem = (((length * 20) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 20) + 7) / 8);
  }
  tmp |= (input[4] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (20 - 4);
  if length == 5 {
    let rem = (((length * 20) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 20) + 7) / 8);
  }
  tmp |= (input[5] - base) << 4;
  if length == 6 {
    let rem = (((length * 20) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 20) + 7) / 8);
  }
  tmp |= (input[6] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (20 - 12);
  if length == 7 {
    let rem = (((length * 20) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 20) + 7) / 8);
  }
  tmp |= (input[7] - base) << 12;
  if length == 8 {
    let rem = (((length * 20) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 20) + 7) / 8);
  }
  unimplemented!()
}
pub fn unpack20_x(base: u32, input: &[u8], output: &mut [u32], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mask = 1048575;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[0] = base + ((tmp >> 0) & mask);
  if length == 1 { return (((length * 20) + 7) / 8); }
  let mut tmp2 = tmp >> 20;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 255) << (20 - 8);
  output[1] = base + tmp2;
  if length == 2 { return (((length * 20) + 7) / 8); }
  output[2] = base + ((tmp >> 8) & mask);
  if length == 3 { return (((length * 20) + 7) / 8); }
  let mut tmp2 = tmp >> 28;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 65535) << (20 - 16);
  output[3] = base + tmp2;
  if length == 4 { return (((length * 20) + 7) / 8); }
  let mut tmp2 = tmp >> 16;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 15) << (20 - 4);
  output[4] = base + tmp2;
  if length == 5 { return (((length * 20) + 7) / 8); }
  output[5] = base + ((tmp >> 4) & mask);
  if length == 6 { return (((length * 20) + 7) / 8); }
  let mut tmp2 = tmp >> 24;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 4095) << (20 - 12);
  output[6] = base + tmp2;
  if length == 7 { return (((length * 20) + 7) / 8); }
  output[7] = base + ((tmp >> 12) & mask);
  if length == 8 { return (((length * 20) + 7) / 8); }
  unimplemented!()
}
pub fn linsearch20_x(base: u32, input: &[u8], length: u32, value: u32, found: &mut i32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mut val = value - base;
  let mask = 1048575;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 0;
    return 0;
  }
  if length == 1 { return (((length * 20) + 7) / 8); }
  let tmp2 = tmp >> 20;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 255) << (20 - 8)) == val {
    *found = 1;
    return 1;
  }
  if length == 2 { return (((length * 20) + 7) / 8); }
  if ((tmp >> 8) & mask) == val {
    *found = 2;
    return 2;
  }
  if length == 3 { return (((length * 20) + 7) / 8); }
  let tmp2 = tmp >> 28;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 65535) << (20 - 16)) == val {
    *found = 3;
    return 3;
  }
  if length == 4 { return (((length * 20) + 7) / 8); }
  let tmp2 = tmp >> 16;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 15) << (20 - 4)) == val {
    *found = 4;
    return 4;
  }
  if length == 5 { return (((length * 20) + 7) / 8); }
  if ((tmp >> 4) & mask) == val {
    *found = 5;
    return 5;
  }
  if length == 6 { return (((length * 20) + 7) / 8); }
  let tmp2 = tmp >> 24;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 4095) << (20 - 12)) == val {
    *found = 6;
    return 6;
  }
  if length == 7 { return (((length * 20) + 7) / 8); }
  if ((tmp >> 12) & mask) == val {
    *found = 7;
    return 7;
  }
  if length == 8 { return (((length * 20) + 7) / 8); }
  unimplemented!()
}
pub fn pack21_x(base: u32, input: &[u32], output: &mut [u8], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  tmp  = (input[0] - base) << 0;
  if length == 1 {
    let rem = (((length * 21) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 21) + 7) / 8);
  }
  tmp |= (input[1] - base) << 21;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (21 - 10);
  if length == 2 {
    let rem = (((length * 21) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 21) + 7) / 8);
  }
  tmp |= (input[2] - base) << 10;
  if length == 3 {
    let rem = (((length * 21) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 21) + 7) / 8);
  }
  tmp |= (input[3] - base) << 31;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (21 - 20);
  if length == 4 {
    let rem = (((length * 21) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 21) + 7) / 8);
  }
  tmp |= (input[4] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (21 - 9);
  if length == 5 {
    let rem = (((length * 21) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 21) + 7) / 8);
  }
  tmp |= (input[5] - base) << 9;
  if length == 6 {
    let rem = (((length * 21) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 21) + 7) / 8);
  }
  tmp |= (input[6] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (21 - 19);
  if length == 7 {
    let rem = (((length * 21) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 21) + 7) / 8);
  }
  tmp |= (input[7] - base) << 19;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (21 - 8);
  if length == 8 {
    let rem = (((length * 21) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 21) + 7) / 8);
  }
  unimplemented!()
}
pub fn unpack21_x(base: u32, input: &[u8], output: &mut [u32], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mask = 2097151;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[0] = base + ((tmp >> 0) & mask);
  if length == 1 { return (((length * 21) + 7) / 8); }
  let mut tmp2 = tmp >> 21;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 1023) << (21 - 10);
  output[1] = base + tmp2;
  if length == 2 { return (((length * 21) + 7) / 8); }
  output[2] = base + ((tmp >> 10) & mask);
  if length == 3 { return (((length * 21) + 7) / 8); }
  let mut tmp2 = tmp >> 31;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 1048575) << (21 - 20);
  output[3] = base + tmp2;
  if length == 4 { return (((length * 21) + 7) / 8); }
  let mut tmp2 = tmp >> 20;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 511) << (21 - 9);
  output[4] = base + tmp2;
  if length == 5 { return (((length * 21) + 7) / 8); }
  output[5] = base + ((tmp >> 9) & mask);
  if length == 6 { return (((length * 21) + 7) / 8); }
  let mut tmp2 = tmp >> 30;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 524287) << (21 - 19);
  output[6] = base + tmp2;
  if length == 7 { return (((length * 21) + 7) / 8); }
  let mut tmp2 = tmp >> 19;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 255) << (21 - 8);
  output[7] = base + tmp2;
  if length == 8 { return (((length * 21) + 7) / 8); }
  unimplemented!()
}
pub fn linsearch21_x(base: u32, input: &[u8], length: u32, value: u32, found: &mut i32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mut val = value - base;
  let mask = 2097151;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 0;
    return 0;
  }
  if length == 1 { return (((length * 21) + 7) / 8); }
  let tmp2 = tmp >> 21;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 1023) << (21 - 10)) == val {
    *found = 1;
    return 1;
  }
  if length == 2 { return (((length * 21) + 7) / 8); }
  if ((tmp >> 10) & mask) == val {
    *found = 2;
    return 2;
  }
  if length == 3 { return (((length * 21) + 7) / 8); }
  let tmp2 = tmp >> 31;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 1048575) << (21 - 20)) == val {
    *found = 3;
    return 3;
  }
  if length == 4 { return (((length * 21) + 7) / 8); }
  let tmp2 = tmp >> 20;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 511) << (21 - 9)) == val {
    *found = 4;
    return 4;
  }
  if length == 5 { return (((length * 21) + 7) / 8); }
  if ((tmp >> 9) & mask) == val {
    *found = 5;
    return 5;
  }
  if length == 6 { return (((length * 21) + 7) / 8); }
  let tmp2 = tmp >> 30;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 524287) << (21 - 19)) == val {
    *found = 6;
    return 6;
  }
  if length == 7 { return (((length * 21) + 7) / 8); }
  let tmp2 = tmp >> 19;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 255) << (21 - 8)) == val {
    *found = 7;
    return 7;
  }
  if length == 8 { return (((length * 21) + 7) / 8); }
  unimplemented!()
}
pub fn pack22_x(base: u32, input: &[u32], output: &mut [u8], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  tmp  = (input[0] - base) << 0;
  if length == 1 {
    let rem = (((length * 22) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 22) + 7) / 8);
  }
  tmp |= (input[1] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (22 - 12);
  if length == 2 {
    let rem = (((length * 22) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 22) + 7) / 8);
  }
  tmp |= (input[2] - base) << 12;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (22 - 2);
  if length == 3 {
    let rem = (((length * 22) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 22) + 7) / 8);
  }
  tmp |= (input[3] - base) << 2;
  if length == 4 {
    let rem = (((length * 22) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 22) + 7) / 8);
  }
  tmp |= (input[4] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (22 - 14);
  if length == 5 {
    let rem = (((length * 22) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 22) + 7) / 8);
  }
  tmp |= (input[5] - base) << 14;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (22 - 4);
  if length == 6 {
    let rem = (((length * 22) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 22) + 7) / 8);
  }
  tmp |= (input[6] - base) << 4;
  if length == 7 {
    let rem = (((length * 22) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 22) + 7) / 8);
  }
  tmp |= (input[7] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (22 - 16);
  if length == 8 {
    let rem = (((length * 22) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 22) + 7) / 8);
  }
  unimplemented!()
}
pub fn unpack22_x(base: u32, input: &[u8], output: &mut [u32], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mask = 4194303;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[0] = base + ((tmp >> 0) & mask);
  if length == 1 { return (((length * 22) + 7) / 8); }
  let mut tmp2 = tmp >> 22;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 4095) << (22 - 12);
  output[1] = base + tmp2;
  if length == 2 { return (((length * 22) + 7) / 8); }
  let mut tmp2 = tmp >> 12;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 3) << (22 - 2);
  output[2] = base + tmp2;
  if length == 3 { return (((length * 22) + 7) / 8); }
  output[3] = base + ((tmp >> 2) & mask);
  if length == 4 { return (((length * 22) + 7) / 8); }
  let mut tmp2 = tmp >> 24;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 16383) << (22 - 14);
  output[4] = base + tmp2;
  if length == 5 { return (((length * 22) + 7) / 8); }
  let mut tmp2 = tmp >> 14;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 15) << (22 - 4);
  output[5] = base + tmp2;
  if length == 6 { return (((length * 22) + 7) / 8); }
  output[6] = base + ((tmp >> 4) & mask);
  if length == 7 { return (((length * 22) + 7) / 8); }
  let mut tmp2 = tmp >> 26;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 65535) << (22 - 16);
  output[7] = base + tmp2;
  if length == 8 { return (((length * 22) + 7) / 8); }
  unimplemented!()
}
pub fn linsearch22_x(base: u32, input: &[u8], length: u32, value: u32, found: &mut i32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mut val = value - base;
  let mask = 4194303;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 0;
    return 0;
  }
  if length == 1 { return (((length * 22) + 7) / 8); }
  let tmp2 = tmp >> 22;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 4095) << (22 - 12)) == val {
    *found = 1;
    return 1;
  }
  if length == 2 { return (((length * 22) + 7) / 8); }
  let tmp2 = tmp >> 12;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 3) << (22 - 2)) == val {
    *found = 2;
    return 2;
  }
  if length == 3 { return (((length * 22) + 7) / 8); }
  if ((tmp >> 2) & mask) == val {
    *found = 3;
    return 3;
  }
  if length == 4 { return (((length * 22) + 7) / 8); }
  let tmp2 = tmp >> 24;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 16383) << (22 - 14)) == val {
    *found = 4;
    return 4;
  }
  if length == 5 { return (((length * 22) + 7) / 8); }
  let tmp2 = tmp >> 14;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 15) << (22 - 4)) == val {
    *found = 5;
    return 5;
  }
  if length == 6 { return (((length * 22) + 7) / 8); }
  if ((tmp >> 4) & mask) == val {
    *found = 6;
    return 6;
  }
  if length == 7 { return (((length * 22) + 7) / 8); }
  let tmp2 = tmp >> 26;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 65535) << (22 - 16)) == val {
    *found = 7;
    return 7;
  }
  if length == 8 { return (((length * 22) + 7) / 8); }
  unimplemented!()
}
pub fn pack23_x(base: u32, input: &[u32], output: &mut [u8], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  tmp  = (input[0] - base) << 0;
  if length == 1 {
    let rem = (((length * 23) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 23) + 7) / 8);
  }
  tmp |= (input[1] - base) << 23;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (23 - 14);
  if length == 2 {
    let rem = (((length * 23) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 23) + 7) / 8);
  }
  tmp |= (input[2] - base) << 14;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (23 - 5);
  if length == 3 {
    let rem = (((length * 23) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 23) + 7) / 8);
  }
  tmp |= (input[3] - base) << 5;
  if length == 4 {
    let rem = (((length * 23) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 23) + 7) / 8);
  }
  tmp |= (input[4] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (23 - 19);
  if length == 5 {
    let rem = (((length * 23) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 23) + 7) / 8);
  }
  tmp |= (input[5] - base) << 19;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (23 - 10);
  if length == 6 {
    let rem = (((length * 23) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 23) + 7) / 8);
  }
  tmp |= (input[6] - base) << 10;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (23 - 1);
  if length == 7 {
    let rem = (((length * 23) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 23) + 7) / 8);
  }
  tmp |= (input[7] - base) << 1;
  if length == 8 {
    let rem = (((length * 23) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 23) + 7) / 8);
  }
  unimplemented!()
}
pub fn unpack23_x(base: u32, input: &[u8], output: &mut [u32], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mask = 8388607;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[0] = base + ((tmp >> 0) & mask);
  if length == 1 { return (((length * 23) + 7) / 8); }
  let mut tmp2 = tmp >> 23;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 16383) << (23 - 14);
  output[1] = base + tmp2;
  if length == 2 { return (((length * 23) + 7) / 8); }
  let mut tmp2 = tmp >> 14;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 31) << (23 - 5);
  output[2] = base + tmp2;
  if length == 3 { return (((length * 23) + 7) / 8); }
  output[3] = base + ((tmp >> 5) & mask);
  if length == 4 { return (((length * 23) + 7) / 8); }
  let mut tmp2 = tmp >> 28;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 524287) << (23 - 19);
  output[4] = base + tmp2;
  if length == 5 { return (((length * 23) + 7) / 8); }
  let mut tmp2 = tmp >> 19;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 1023) << (23 - 10);
  output[5] = base + tmp2;
  if length == 6 { return (((length * 23) + 7) / 8); }
  let mut tmp2 = tmp >> 10;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 1) << (23 - 1);
  output[6] = base + tmp2;
  if length == 7 { return (((length * 23) + 7) / 8); }
  output[7] = base + ((tmp >> 1) & mask);
  if length == 8 { return (((length * 23) + 7) / 8); }
  unimplemented!()
}
pub fn linsearch23_x(base: u32, input: &[u8], length: u32, value: u32, found: &mut i32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mut val = value - base;
  let mask = 8388607;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 0;
    return 0;
  }
  if length == 1 { return (((length * 23) + 7) / 8); }
  let tmp2 = tmp >> 23;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 16383) << (23 - 14)) == val {
    *found = 1;
    return 1;
  }
  if length == 2 { return (((length * 23) + 7) / 8); }
  let tmp2 = tmp >> 14;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 31) << (23 - 5)) == val {
    *found = 2;
    return 2;
  }
  if length == 3 { return (((length * 23) + 7) / 8); }
  if ((tmp >> 5) & mask) == val {
    *found = 3;
    return 3;
  }
  if length == 4 { return (((length * 23) + 7) / 8); }
  let tmp2 = tmp >> 28;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 524287) << (23 - 19)) == val {
    *found = 4;
    return 4;
  }
  if length == 5 { return (((length * 23) + 7) / 8); }
  let tmp2 = tmp >> 19;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 1023) << (23 - 10)) == val {
    *found = 5;
    return 5;
  }
  if length == 6 { return (((length * 23) + 7) / 8); }
  let tmp2 = tmp >> 10;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 1) << (23 - 1)) == val {
    *found = 6;
    return 6;
  }
  if length == 7 { return (((length * 23) + 7) / 8); }
  if ((tmp >> 1) & mask) == val {
    *found = 7;
    return 7;
  }
  if length == 8 { return (((length * 23) + 7) / 8); }
  unimplemented!()
}
pub fn pack24_x(base: u32, input: &[u32], output: &mut [u8], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  tmp  = (input[0] - base) << 0;
  if length == 1 {
    let rem = (((length * 24) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 24) + 7) / 8);
  }
  tmp |= (input[1] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (24 - 16);
  if length == 2 {
    let rem = (((length * 24) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 24) + 7) / 8);
  }
  tmp |= (input[2] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (24 - 8);
  if length == 3 {
    let rem = (((length * 24) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 24) + 7) / 8);
  }
  tmp |= (input[3] - base) << 8;
  if length == 4 {
    let rem = (((length * 24) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 24) + 7) / 8);
  }
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) << 0;
  if length == 5 {
    let rem = (((length * 24) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 24) + 7) / 8);
  }
  tmp |= (input[5] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (24 - 16);
  if length == 6 {
    let rem = (((length * 24) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 24) + 7) / 8);
  }
  tmp |= (input[6] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (24 - 8);
  if length == 7 {
    let rem = (((length * 24) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 24) + 7) / 8);
  }
  tmp |= (input[7] - base) << 8;
  if length == 8 {
    let rem = (((length * 24) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 24) + 7) / 8);
  }
  unimplemented!()
}
pub fn unpack24_x(base: u32, input: &[u8], output: &mut [u32], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mask = 16777215;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[0] = base + ((tmp >> 0) & mask);
  if length == 1 { return (((length * 24) + 7) / 8); }
  let mut tmp2 = tmp >> 24;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 65535) << (24 - 16);
  output[1] = base + tmp2;
  if length == 2 { return (((length * 24) + 7) / 8); }
  let mut tmp2 = tmp >> 16;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 255) << (24 - 8);
  output[2] = base + tmp2;
  if length == 3 { return (((length * 24) + 7) / 8); }
  output[3] = base + ((tmp >> 8) & mask);
  if length == 4 { return (((length * 24) + 7) / 8); }
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[4] = base + ((tmp >> 0) & mask);
  if length == 5 { return (((length * 24) + 7) / 8); }
  let mut tmp2 = tmp >> 24;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 65535) << (24 - 16);
  output[5] = base + tmp2;
  if length == 6 { return (((length * 24) + 7) / 8); }
  let mut tmp2 = tmp >> 16;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 255) << (24 - 8);
  output[6] = base + tmp2;
  if length == 7 { return (((length * 24) + 7) / 8); }
  output[7] = base + ((tmp >> 8) & mask);
  if length == 8 { return (((length * 24) + 7) / 8); }
  unimplemented!()
}
pub fn linsearch24_x(base: u32, input: &[u8], length: u32, value: u32, found: &mut i32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mut val = value - base;
  let mask = 16777215;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 0;
    return 0;
  }
  if length == 1 { return (((length * 24) + 7) / 8); }
  let tmp2 = tmp >> 24;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 65535) << (24 - 16)) == val {
    *found = 1;
    return 1;
  }
  if length == 2 { return (((length * 24) + 7) / 8); }
  let tmp2 = tmp >> 16;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 255) << (24 - 8)) == val {
    *found = 2;
    return 2;
  }
  if length == 3 { return (((length * 24) + 7) / 8); }
  if ((tmp >> 8) & mask) == val {
    *found = 3;
    return 3;
  }
  if length == 4 { return (((length * 24) + 7) / 8); }
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 4;
    return 4;
  }
  if length == 5 { return (((length * 24) + 7) / 8); }
  let tmp2 = tmp >> 24;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 65535) << (24 - 16)) == val {
    *found = 5;
    return 5;
  }
  if length == 6 { return (((length * 24) + 7) / 8); }
  let tmp2 = tmp >> 16;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 255) << (24 - 8)) == val {
    *found = 6;
    return 6;
  }
  if length == 7 { return (((length * 24) + 7) / 8); }
  if ((tmp >> 8) & mask) == val {
    *found = 7;
    return 7;
  }
  if length == 8 { return (((length * 24) + 7) / 8); }
  unimplemented!()
}
pub fn pack25_x(base: u32, input: &[u32], output: &mut [u8], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  tmp  = (input[0] - base) << 0;
  if length == 1 {
    let rem = (((length * 25) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 25) + 7) / 8);
  }
  tmp |= (input[1] - base) << 25;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (25 - 18);
  if length == 2 {
    let rem = (((length * 25) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 25) + 7) / 8);
  }
  tmp |= (input[2] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (25 - 11);
  if length == 3 {
    let rem = (((length * 25) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 25) + 7) / 8);
  }
  tmp |= (input[3] - base) << 11;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (25 - 4);
  if length == 4 {
    let rem = (((length * 25) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 25) + 7) / 8);
  }
  tmp |= (input[4] - base) << 4;
  if length == 5 {
    let rem = (((length * 25) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 25) + 7) / 8);
  }
  tmp |= (input[5] - base) << 29;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (25 - 22);
  if length == 6 {
    let rem = (((length * 25) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 25) + 7) / 8);
  }
  tmp |= (input[6] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (25 - 15);
  if length == 7 {
    let rem = (((length * 25) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 25) + 7) / 8);
  }
  tmp |= (input[7] - base) << 15;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (25 - 8);
  if length == 8 {
    let rem = (((length * 25) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 25) + 7) / 8);
  }
  unimplemented!()
}
pub fn unpack25_x(base: u32, input: &[u8], output: &mut [u32], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mask = 33554431;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[0] = base + ((tmp >> 0) & mask);
  if length == 1 { return (((length * 25) + 7) / 8); }
  let mut tmp2 = tmp >> 25;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 262143) << (25 - 18);
  output[1] = base + tmp2;
  if length == 2 { return (((length * 25) + 7) / 8); }
  let mut tmp2 = tmp >> 18;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 2047) << (25 - 11);
  output[2] = base + tmp2;
  if length == 3 { return (((length * 25) + 7) / 8); }
  let mut tmp2 = tmp >> 11;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 15) << (25 - 4);
  output[3] = base + tmp2;
  if length == 4 { return (((length * 25) + 7) / 8); }
  output[4] = base + ((tmp >> 4) & mask);
  if length == 5 { return (((length * 25) + 7) / 8); }
  let mut tmp2 = tmp >> 29;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 4194303) << (25 - 22);
  output[5] = base + tmp2;
  if length == 6 { return (((length * 25) + 7) / 8); }
  let mut tmp2 = tmp >> 22;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 32767) << (25 - 15);
  output[6] = base + tmp2;
  if length == 7 { return (((length * 25) + 7) / 8); }
  let mut tmp2 = tmp >> 15;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 255) << (25 - 8);
  output[7] = base + tmp2;
  if length == 8 { return (((length * 25) + 7) / 8); }
  unimplemented!()
}
pub fn linsearch25_x(base: u32, input: &[u8], length: u32, value: u32, found: &mut i32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mut val = value - base;
  let mask = 33554431;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 0;
    return 0;
  }
  if length == 1 { return (((length * 25) + 7) / 8); }
  let tmp2 = tmp >> 25;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 262143) << (25 - 18)) == val {
    *found = 1;
    return 1;
  }
  if length == 2 { return (((length * 25) + 7) / 8); }
  let tmp2 = tmp >> 18;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 2047) << (25 - 11)) == val {
    *found = 2;
    return 2;
  }
  if length == 3 { return (((length * 25) + 7) / 8); }
  let tmp2 = tmp >> 11;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 15) << (25 - 4)) == val {
    *found = 3;
    return 3;
  }
  if length == 4 { return (((length * 25) + 7) / 8); }
  if ((tmp >> 4) & mask) == val {
    *found = 4;
    return 4;
  }
  if length == 5 { return (((length * 25) + 7) / 8); }
  let tmp2 = tmp >> 29;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 4194303) << (25 - 22)) == val {
    *found = 5;
    return 5;
  }
  if length == 6 { return (((length * 25) + 7) / 8); }
  let tmp2 = tmp >> 22;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 32767) << (25 - 15)) == val {
    *found = 6;
    return 6;
  }
  if length == 7 { return (((length * 25) + 7) / 8); }
  let tmp2 = tmp >> 15;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 255) << (25 - 8)) == val {
    *found = 7;
    return 7;
  }
  if length == 8 { return (((length * 25) + 7) / 8); }
  unimplemented!()
}
pub fn pack26_x(base: u32, input: &[u32], output: &mut [u8], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  tmp  = (input[0] - base) << 0;
  if length == 1 {
    let rem = (((length * 26) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 26) + 7) / 8);
  }
  tmp |= (input[1] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (26 - 20);
  if length == 2 {
    let rem = (((length * 26) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 26) + 7) / 8);
  }
  tmp |= (input[2] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (26 - 14);
  if length == 3 {
    let rem = (((length * 26) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 26) + 7) / 8);
  }
  tmp |= (input[3] - base) << 14;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (26 - 8);
  if length == 4 {
    let rem = (((length * 26) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 26) + 7) / 8);
  }
  tmp |= (input[4] - base) << 8;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (26 - 2);
  if length == 5 {
    let rem = (((length * 26) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 26) + 7) / 8);
  }
  tmp |= (input[5] - base) << 2;
  if length == 6 {
    let rem = (((length * 26) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 26) + 7) / 8);
  }
  tmp |= (input[6] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (26 - 22);
  if length == 7 {
    let rem = (((length * 26) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 26) + 7) / 8);
  }
  tmp |= (input[7] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (26 - 16);
  if length == 8 {
    let rem = (((length * 26) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 26) + 7) / 8);
  }
  unimplemented!()
}
pub fn unpack26_x(base: u32, input: &[u8], output: &mut [u32], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mask = 67108863;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[0] = base + ((tmp >> 0) & mask);
  if length == 1 { return (((length * 26) + 7) / 8); }
  let mut tmp2 = tmp >> 26;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 1048575) << (26 - 20);
  output[1] = base + tmp2;
  if length == 2 { return (((length * 26) + 7) / 8); }
  let mut tmp2 = tmp >> 20;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 16383) << (26 - 14);
  output[2] = base + tmp2;
  if length == 3 { return (((length * 26) + 7) / 8); }
  let mut tmp2 = tmp >> 14;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 255) << (26 - 8);
  output[3] = base + tmp2;
  if length == 4 { return (((length * 26) + 7) / 8); }
  let mut tmp2 = tmp >> 8;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 3) << (26 - 2);
  output[4] = base + tmp2;
  if length == 5 { return (((length * 26) + 7) / 8); }
  output[5] = base + ((tmp >> 2) & mask);
  if length == 6 { return (((length * 26) + 7) / 8); }
  let mut tmp2 = tmp >> 28;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 4194303) << (26 - 22);
  output[6] = base + tmp2;
  if length == 7 { return (((length * 26) + 7) / 8); }
  let mut tmp2 = tmp >> 22;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 65535) << (26 - 16);
  output[7] = base + tmp2;
  if length == 8 { return (((length * 26) + 7) / 8); }
  unimplemented!()
}
pub fn linsearch26_x(base: u32, input: &[u8], length: u32, value: u32, found: &mut i32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mut val = value - base;
  let mask = 67108863;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 0;
    return 0;
  }
  if length == 1 { return (((length * 26) + 7) / 8); }
  let tmp2 = tmp >> 26;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 1048575) << (26 - 20)) == val {
    *found = 1;
    return 1;
  }
  if length == 2 { return (((length * 26) + 7) / 8); }
  let tmp2 = tmp >> 20;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 16383) << (26 - 14)) == val {
    *found = 2;
    return 2;
  }
  if length == 3 { return (((length * 26) + 7) / 8); }
  let tmp2 = tmp >> 14;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 255) << (26 - 8)) == val {
    *found = 3;
    return 3;
  }
  if length == 4 { return (((length * 26) + 7) / 8); }
  let tmp2 = tmp >> 8;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 3) << (26 - 2)) == val {
    *found = 4;
    return 4;
  }
  if length == 5 { return (((length * 26) + 7) / 8); }
  if ((tmp >> 2) & mask) == val {
    *found = 5;
    return 5;
  }
  if length == 6 { return (((length * 26) + 7) / 8); }
  let tmp2 = tmp >> 28;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 4194303) << (26 - 22)) == val {
    *found = 6;
    return 6;
  }
  if length == 7 { return (((length * 26) + 7) / 8); }
  let tmp2 = tmp >> 22;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 65535) << (26 - 16)) == val {
    *found = 7;
    return 7;
  }
  if length == 8 { return (((length * 26) + 7) / 8); }
  unimplemented!()
}
pub fn pack27_x(base: u32, input: &[u32], output: &mut [u8], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  tmp  = (input[0] - base) << 0;
  if length == 1 {
    let rem = (((length * 27) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 27) + 7) / 8);
  }
  tmp |= (input[1] - base) << 27;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (27 - 22);
  if length == 2 {
    let rem = (((length * 27) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 27) + 7) / 8);
  }
  tmp |= (input[2] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (27 - 17);
  if length == 3 {
    let rem = (((length * 27) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 27) + 7) / 8);
  }
  tmp |= (input[3] - base) << 17;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (27 - 12);
  if length == 4 {
    let rem = (((length * 27) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 27) + 7) / 8);
  }
  tmp |= (input[4] - base) << 12;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (27 - 7);
  if length == 5 {
    let rem = (((length * 27) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 27) + 7) / 8);
  }
  tmp |= (input[5] - base) << 7;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (27 - 2);
  if length == 6 {
    let rem = (((length * 27) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 27) + 7) / 8);
  }
  tmp |= (input[6] - base) << 2;
  if length == 7 {
    let rem = (((length * 27) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 27) + 7) / 8);
  }
  tmp |= (input[7] - base) << 29;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (27 - 24);
  if length == 8 {
    let rem = (((length * 27) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 27) + 7) / 8);
  }
  unimplemented!()
}
pub fn unpack27_x(base: u32, input: &[u8], output: &mut [u32], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mask = 134217727;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[0] = base + ((tmp >> 0) & mask);
  if length == 1 { return (((length * 27) + 7) / 8); }
  let mut tmp2 = tmp >> 27;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 4194303) << (27 - 22);
  output[1] = base + tmp2;
  if length == 2 { return (((length * 27) + 7) / 8); }
  let mut tmp2 = tmp >> 22;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 131071) << (27 - 17);
  output[2] = base + tmp2;
  if length == 3 { return (((length * 27) + 7) / 8); }
  let mut tmp2 = tmp >> 17;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 4095) << (27 - 12);
  output[3] = base + tmp2;
  if length == 4 { return (((length * 27) + 7) / 8); }
  let mut tmp2 = tmp >> 12;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 127) << (27 - 7);
  output[4] = base + tmp2;
  if length == 5 { return (((length * 27) + 7) / 8); }
  let mut tmp2 = tmp >> 7;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 3) << (27 - 2);
  output[5] = base + tmp2;
  if length == 6 { return (((length * 27) + 7) / 8); }
  output[6] = base + ((tmp >> 2) & mask);
  if length == 7 { return (((length * 27) + 7) / 8); }
  let mut tmp2 = tmp >> 29;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 16777215) << (27 - 24);
  output[7] = base + tmp2;
  if length == 8 { return (((length * 27) + 7) / 8); }
  unimplemented!()
}
pub fn linsearch27_x(base: u32, input: &[u8], length: u32, value: u32, found: &mut i32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mut val = value - base;
  let mask = 134217727;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 0;
    return 0;
  }
  if length == 1 { return (((length * 27) + 7) / 8); }
  let tmp2 = tmp >> 27;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 4194303) << (27 - 22)) == val {
    *found = 1;
    return 1;
  }
  if length == 2 { return (((length * 27) + 7) / 8); }
  let tmp2 = tmp >> 22;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 131071) << (27 - 17)) == val {
    *found = 2;
    return 2;
  }
  if length == 3 { return (((length * 27) + 7) / 8); }
  let tmp2 = tmp >> 17;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 4095) << (27 - 12)) == val {
    *found = 3;
    return 3;
  }
  if length == 4 { return (((length * 27) + 7) / 8); }
  let tmp2 = tmp >> 12;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 127) << (27 - 7)) == val {
    *found = 4;
    return 4;
  }
  if length == 5 { return (((length * 27) + 7) / 8); }
  let tmp2 = tmp >> 7;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 3) << (27 - 2)) == val {
    *found = 5;
    return 5;
  }
  if length == 6 { return (((length * 27) + 7) / 8); }
  if ((tmp >> 2) & mask) == val {
    *found = 6;
    return 6;
  }
  if length == 7 { return (((length * 27) + 7) / 8); }
  let tmp2 = tmp >> 29;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 16777215) << (27 - 24)) == val {
    *found = 7;
    return 7;
  }
  if length == 8 { return (((length * 27) + 7) / 8); }
  unimplemented!()
}
pub fn pack28_x(base: u32, input: &[u32], output: &mut [u8], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  tmp  = (input[0] - base) << 0;
  if length == 1 {
    let rem = (((length * 28) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 28) + 7) / 8);
  }
  tmp |= (input[1] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (28 - 24);
  if length == 2 {
    let rem = (((length * 28) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 28) + 7) / 8);
  }
  tmp |= (input[2] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (28 - 20);
  if length == 3 {
    let rem = (((length * 28) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 28) + 7) / 8);
  }
  tmp |= (input[3] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (28 - 16);
  if length == 4 {
    let rem = (((length * 28) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 28) + 7) / 8);
  }
  tmp |= (input[4] - base) << 16;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (28 - 12);
  if length == 5 {
    let rem = (((length * 28) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 28) + 7) / 8);
  }
  tmp |= (input[5] - base) << 12;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (28 - 8);
  if length == 6 {
    let rem = (((length * 28) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 28) + 7) / 8);
  }
  tmp |= (input[6] - base) << 8;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (28 - 4);
  if length == 7 {
    let rem = (((length * 28) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 28) + 7) / 8);
  }
  tmp |= (input[7] - base) << 4;
  if length == 8 {
    let rem = (((length * 28) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 28) + 7) / 8);
  }
  unimplemented!()
}
pub fn unpack28_x(base: u32, input: &[u8], output: &mut [u32], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mask = 268435455;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[0] = base + ((tmp >> 0) & mask);
  if length == 1 { return (((length * 28) + 7) / 8); }
  let mut tmp2 = tmp >> 28;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 16777215) << (28 - 24);
  output[1] = base + tmp2;
  if length == 2 { return (((length * 28) + 7) / 8); }
  let mut tmp2 = tmp >> 24;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 1048575) << (28 - 20);
  output[2] = base + tmp2;
  if length == 3 { return (((length * 28) + 7) / 8); }
  let mut tmp2 = tmp >> 20;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 65535) << (28 - 16);
  output[3] = base + tmp2;
  if length == 4 { return (((length * 28) + 7) / 8); }
  let mut tmp2 = tmp >> 16;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 4095) << (28 - 12);
  output[4] = base + tmp2;
  if length == 5 { return (((length * 28) + 7) / 8); }
  let mut tmp2 = tmp >> 12;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 255) << (28 - 8);
  output[5] = base + tmp2;
  if length == 6 { return (((length * 28) + 7) / 8); }
  let mut tmp2 = tmp >> 8;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 15) << (28 - 4);
  output[6] = base + tmp2;
  if length == 7 { return (((length * 28) + 7) / 8); }
  output[7] = base + ((tmp >> 4) & mask);
  if length == 8 { return (((length * 28) + 7) / 8); }
  unimplemented!()
}
pub fn linsearch28_x(base: u32, input: &[u8], length: u32, value: u32, found: &mut i32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mut val = value - base;
  let mask = 268435455;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 0;
    return 0;
  }
  if length == 1 { return (((length * 28) + 7) / 8); }
  let tmp2 = tmp >> 28;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 16777215) << (28 - 24)) == val {
    *found = 1;
    return 1;
  }
  if length == 2 { return (((length * 28) + 7) / 8); }
  let tmp2 = tmp >> 24;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 1048575) << (28 - 20)) == val {
    *found = 2;
    return 2;
  }
  if length == 3 { return (((length * 28) + 7) / 8); }
  let tmp2 = tmp >> 20;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 65535) << (28 - 16)) == val {
    *found = 3;
    return 3;
  }
  if length == 4 { return (((length * 28) + 7) / 8); }
  let tmp2 = tmp >> 16;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 4095) << (28 - 12)) == val {
    *found = 4;
    return 4;
  }
  if length == 5 { return (((length * 28) + 7) / 8); }
  let tmp2 = tmp >> 12;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 255) << (28 - 8)) == val {
    *found = 5;
    return 5;
  }
  if length == 6 { return (((length * 28) + 7) / 8); }
  let tmp2 = tmp >> 8;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 15) << (28 - 4)) == val {
    *found = 6;
    return 6;
  }
  if length == 7 { return (((length * 28) + 7) / 8); }
  if ((tmp >> 4) & mask) == val {
    *found = 7;
    return 7;
  }
  if length == 8 { return (((length * 28) + 7) / 8); }
  unimplemented!()
}
pub fn pack29_x(base: u32, input: &[u32], output: &mut [u8], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  tmp  = (input[0] - base) << 0;
  if length == 1 {
    let rem = (((length * 29) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 29) + 7) / 8);
  }
  tmp |= (input[1] - base) << 29;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (29 - 26);
  if length == 2 {
    let rem = (((length * 29) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 29) + 7) / 8);
  }
  tmp |= (input[2] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (29 - 23);
  if length == 3 {
    let rem = (((length * 29) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 29) + 7) / 8);
  }
  tmp |= (input[3] - base) << 23;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (29 - 20);
  if length == 4 {
    let rem = (((length * 29) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 29) + 7) / 8);
  }
  tmp |= (input[4] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (29 - 17);
  if length == 5 {
    let rem = (((length * 29) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 29) + 7) / 8);
  }
  tmp |= (input[5] - base) << 17;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (29 - 14);
  if length == 6 {
    let rem = (((length * 29) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 29) + 7) / 8);
  }
  tmp |= (input[6] - base) << 14;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (29 - 11);
  if length == 7 {
    let rem = (((length * 29) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 29) + 7) / 8);
  }
  tmp |= (input[7] - base) << 11;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (29 - 8);
  if length == 8 {
    let rem = (((length * 29) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 29) + 7) / 8);
  }
  unimplemented!()
}
pub fn unpack29_x(base: u32, input: &[u8], output: &mut [u32], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mask = 536870911;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[0] = base + ((tmp >> 0) & mask);
  if length == 1 { return (((length * 29) + 7) / 8); }
  let mut tmp2 = tmp >> 29;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 67108863) << (29 - 26);
  output[1] = base + tmp2;
  if length == 2 { return (((length * 29) + 7) / 8); }
  let mut tmp2 = tmp >> 26;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 8388607) << (29 - 23);
  output[2] = base + tmp2;
  if length == 3 { return (((length * 29) + 7) / 8); }
  let mut tmp2 = tmp >> 23;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 1048575) << (29 - 20);
  output[3] = base + tmp2;
  if length == 4 { return (((length * 29) + 7) / 8); }
  let mut tmp2 = tmp >> 20;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 131071) << (29 - 17);
  output[4] = base + tmp2;
  if length == 5 { return (((length * 29) + 7) / 8); }
  let mut tmp2 = tmp >> 17;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 16383) << (29 - 14);
  output[5] = base + tmp2;
  if length == 6 { return (((length * 29) + 7) / 8); }
  let mut tmp2 = tmp >> 14;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 2047) << (29 - 11);
  output[6] = base + tmp2;
  if length == 7 { return (((length * 29) + 7) / 8); }
  let mut tmp2 = tmp >> 11;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 255) << (29 - 8);
  output[7] = base + tmp2;
  if length == 8 { return (((length * 29) + 7) / 8); }
  unimplemented!()
}
pub fn linsearch29_x(base: u32, input: &[u8], length: u32, value: u32, found: &mut i32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mut val = value - base;
  let mask = 536870911;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 0;
    return 0;
  }
  if length == 1 { return (((length * 29) + 7) / 8); }
  let tmp2 = tmp >> 29;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 67108863) << (29 - 26)) == val {
    *found = 1;
    return 1;
  }
  if length == 2 { return (((length * 29) + 7) / 8); }
  let tmp2 = tmp >> 26;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 8388607) << (29 - 23)) == val {
    *found = 2;
    return 2;
  }
  if length == 3 { return (((length * 29) + 7) / 8); }
  let tmp2 = tmp >> 23;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 1048575) << (29 - 20)) == val {
    *found = 3;
    return 3;
  }
  if length == 4 { return (((length * 29) + 7) / 8); }
  let tmp2 = tmp >> 20;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 131071) << (29 - 17)) == val {
    *found = 4;
    return 4;
  }
  if length == 5 { return (((length * 29) + 7) / 8); }
  let tmp2 = tmp >> 17;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 16383) << (29 - 14)) == val {
    *found = 5;
    return 5;
  }
  if length == 6 { return (((length * 29) + 7) / 8); }
  let tmp2 = tmp >> 14;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 2047) << (29 - 11)) == val {
    *found = 6;
    return 6;
  }
  if length == 7 { return (((length * 29) + 7) / 8); }
  let tmp2 = tmp >> 11;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 255) << (29 - 8)) == val {
    *found = 7;
    return 7;
  }
  if length == 8 { return (((length * 29) + 7) / 8); }
  unimplemented!()
}
pub fn pack30_x(base: u32, input: &[u32], output: &mut [u8], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  tmp  = (input[0] - base) << 0;
  if length == 1 {
    let rem = (((length * 30) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 30) + 7) / 8);
  }
  tmp |= (input[1] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (30 - 28);
  if length == 2 {
    let rem = (((length * 30) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 30) + 7) / 8);
  }
  tmp |= (input[2] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (30 - 26);
  if length == 3 {
    let rem = (((length * 30) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 30) + 7) / 8);
  }
  tmp |= (input[3] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (30 - 24);
  if length == 4 {
    let rem = (((length * 30) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 30) + 7) / 8);
  }
  tmp |= (input[4] - base) << 24;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (30 - 22);
  if length == 5 {
    let rem = (((length * 30) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 30) + 7) / 8);
  }
  tmp |= (input[5] - base) << 22;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (30 - 20);
  if length == 6 {
    let rem = (((length * 30) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 30) + 7) / 8);
  }
  tmp |= (input[6] - base) << 20;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (30 - 18);
  if length == 7 {
    let rem = (((length * 30) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 30) + 7) / 8);
  }
  tmp |= (input[7] - base) << 18;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (30 - 16);
  if length == 8 {
    let rem = (((length * 30) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 30) + 7) / 8);
  }
  unimplemented!()
}
pub fn unpack30_x(base: u32, input: &[u8], output: &mut [u32], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mask = 1073741823;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[0] = base + ((tmp >> 0) & mask);
  if length == 1 { return (((length * 30) + 7) / 8); }
  let mut tmp2 = tmp >> 30;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 268435455) << (30 - 28);
  output[1] = base + tmp2;
  if length == 2 { return (((length * 30) + 7) / 8); }
  let mut tmp2 = tmp >> 28;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 67108863) << (30 - 26);
  output[2] = base + tmp2;
  if length == 3 { return (((length * 30) + 7) / 8); }
  let mut tmp2 = tmp >> 26;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 16777215) << (30 - 24);
  output[3] = base + tmp2;
  if length == 4 { return (((length * 30) + 7) / 8); }
  let mut tmp2 = tmp >> 24;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 4194303) << (30 - 22);
  output[4] = base + tmp2;
  if length == 5 { return (((length * 30) + 7) / 8); }
  let mut tmp2 = tmp >> 22;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 1048575) << (30 - 20);
  output[5] = base + tmp2;
  if length == 6 { return (((length * 30) + 7) / 8); }
  let mut tmp2 = tmp >> 20;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 262143) << (30 - 18);
  output[6] = base + tmp2;
  if length == 7 { return (((length * 30) + 7) / 8); }
  let mut tmp2 = tmp >> 18;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 65535) << (30 - 16);
  output[7] = base + tmp2;
  if length == 8 { return (((length * 30) + 7) / 8); }
  unimplemented!()
}
pub fn linsearch30_x(base: u32, input: &[u8], length: u32, value: u32, found: &mut i32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mut val = value - base;
  let mask = 1073741823;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 0;
    return 0;
  }
  if length == 1 { return (((length * 30) + 7) / 8); }
  let tmp2 = tmp >> 30;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 268435455) << (30 - 28)) == val {
    *found = 1;
    return 1;
  }
  if length == 2 { return (((length * 30) + 7) / 8); }
  let tmp2 = tmp >> 28;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 67108863) << (30 - 26)) == val {
    *found = 2;
    return 2;
  }
  if length == 3 { return (((length * 30) + 7) / 8); }
  let tmp2 = tmp >> 26;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 16777215) << (30 - 24)) == val {
    *found = 3;
    return 3;
  }
  if length == 4 { return (((length * 30) + 7) / 8); }
  let tmp2 = tmp >> 24;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 4194303) << (30 - 22)) == val {
    *found = 4;
    return 4;
  }
  if length == 5 { return (((length * 30) + 7) / 8); }
  let tmp2 = tmp >> 22;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 1048575) << (30 - 20)) == val {
    *found = 5;
    return 5;
  }
  if length == 6 { return (((length * 30) + 7) / 8); }
  let tmp2 = tmp >> 20;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 262143) << (30 - 18)) == val {
    *found = 6;
    return 6;
  }
  if length == 7 { return (((length * 30) + 7) / 8); }
  let tmp2 = tmp >> 18;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 65535) << (30 - 16)) == val {
    *found = 7;
    return 7;
  }
  if length == 8 { return (((length * 30) + 7) / 8); }
  unimplemented!()
}
pub fn pack31_x(base: u32, input: &[u32], output: &mut [u8], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  tmp  = (input[0] - base) << 0;
  if length == 1 {
    let rem = (((length * 31) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 31) + 7) / 8);
  }
  tmp |= (input[1] - base) << 31;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) >> (31 - 30);
  if length == 2 {
    let rem = (((length * 31) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 31) + 7) / 8);
  }
  tmp |= (input[2] - base) << 30;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) >> (31 - 29);
  if length == 3 {
    let rem = (((length * 31) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 31) + 7) / 8);
  }
  tmp |= (input[3] - base) << 29;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) >> (31 - 28);
  if length == 4 {
    let rem = (((length * 31) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 31) + 7) / 8);
  }
  tmp |= (input[4] - base) << 28;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) >> (31 - 27);
  if length == 5 {
    let rem = (((length * 31) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 31) + 7) / 8);
  }
  tmp |= (input[5] - base) << 27;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) >> (31 - 26);
  if length == 6 {
    let rem = (((length * 31) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 31) + 7) / 8);
  }
  tmp |= (input[6] - base) << 26;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) >> (31 - 25);
  if length == 7 {
    let rem = (((length * 31) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 31) + 7) / 8);
  }
  tmp |= (input[7] - base) << 25;
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) >> (31 - 24);
  if length == 8 {
    let rem = (((length * 31) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 31) + 7) / 8);
  }
  unimplemented!()
}
pub fn unpack31_x(base: u32, input: &[u8], output: &mut [u32], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mask = 2147483647;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[0] = base + ((tmp >> 0) & mask);
  if length == 1 { return (((length * 31) + 7) / 8); }
  let mut tmp2 = tmp >> 31;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 1073741823) << (31 - 30);
  output[1] = base + tmp2;
  if length == 2 { return (((length * 31) + 7) / 8); }
  let mut tmp2 = tmp >> 30;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 536870911) << (31 - 29);
  output[2] = base + tmp2;
  if length == 3 { return (((length * 31) + 7) / 8); }
  let mut tmp2 = tmp >> 29;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 268435455) << (31 - 28);
  output[3] = base + tmp2;
  if length == 4 { return (((length * 31) + 7) / 8); }
  let mut tmp2 = tmp >> 28;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 134217727) << (31 - 27);
  output[4] = base + tmp2;
  if length == 5 { return (((length * 31) + 7) / 8); }
  let mut tmp2 = tmp >> 27;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 67108863) << (31 - 26);
  output[5] = base + tmp2;
  if length == 6 { return (((length * 31) + 7) / 8); }
  let mut tmp2 = tmp >> 26;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 33554431) << (31 - 25);
  output[6] = base + tmp2;
  if length == 7 { return (((length * 31) + 7) / 8); }
  let mut tmp2 = tmp >> 25;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  tmp2 |= (tmp & 16777215) << (31 - 24);
  output[7] = base + tmp2;
  if length == 8 { return (((length * 31) + 7) / 8); }
  unimplemented!()
}
pub fn linsearch31_x(base: u32, input: &[u8], length: u32, value: u32, found: &mut i32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mut val = value - base;
  let mask = 2147483647;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 0;
    return 0;
  }
  if length == 1 { return (((length * 31) + 7) / 8); }
  let tmp2 = tmp >> 31;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 1073741823) << (31 - 30)) == val {
    *found = 1;
    return 1;
  }
  if length == 2 { return (((length * 31) + 7) / 8); }
  let tmp2 = tmp >> 30;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 536870911) << (31 - 29)) == val {
    *found = 2;
    return 2;
  }
  if length == 3 { return (((length * 31) + 7) / 8); }
  let tmp2 = tmp >> 29;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 268435455) << (31 - 28)) == val {
    *found = 3;
    return 3;
  }
  if length == 4 { return (((length * 31) + 7) / 8); }
  let tmp2 = tmp >> 28;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 134217727) << (31 - 27)) == val {
    *found = 4;
    return 4;
  }
  if length == 5 { return (((length * 31) + 7) / 8); }
  let tmp2 = tmp >> 27;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 67108863) << (31 - 26)) == val {
    *found = 5;
    return 5;
  }
  if length == 6 { return (((length * 31) + 7) / 8); }
  let tmp2 = tmp >> 26;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 33554431) << (31 - 25)) == val {
    *found = 6;
    return 6;
  }
  if length == 7 { return (((length * 31) + 7) / 8); }
  let tmp2 = tmp >> 25;
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if (tmp2 | (tmp & 16777215) << (31 - 24)) == val {
    *found = 7;
    return 7;
  }
  if length == 8 { return (((length * 31) + 7) / 8); }
  unimplemented!()
}
pub fn pack32_x(base: u32, input: &[u32], output: &mut [u8], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  tmp  = (input[0] - base) << 0;
  if length == 1 {
    let rem = (((length * 32) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 32) + 7) / 8);
  }
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[1] - base) << 0;
  if length == 2 {
    let rem = (((length * 32) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 32) + 7) / 8);
  }
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[2] - base) << 0;
  if length == 3 {
    let rem = (((length * 32) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 32) + 7) / 8);
  }
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[3] - base) << 0;
  if length == 4 {
    let rem = (((length * 32) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 32) + 7) / 8);
  }
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[4] - base) << 0;
  if length == 5 {
    let rem = (((length * 32) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 32) + 7) / 8);
  }
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[5] - base) << 0;
  if length == 6 {
    let rem = (((length * 32) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 32) + 7) / 8);
  }
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[6] - base) << 0;
  if length == 7 {
    let rem = (((length * 32) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 32) + 7) / 8);
  }
  output[offset..offset+4].copy_from_slice(&tmp.to_ne_bytes());
  offset += 4;
  tmp  = (input[7] - base) << 0;
  if length == 8 {
    let rem = (((length * 32) + 7) / 8) % 4;
    let limit = if rem == 0 { 4 } else { rem as usize };
    output[offset..offset+limit].copy_from_slice(&tmp.to_ne_bytes()[..limit]);
    return (((length * 32) + 7) / 8);
  }
  unimplemented!()
}
pub fn unpack32_x(base: u32, input: &[u8], output: &mut [u32], length: u32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mask = 4294967295;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[0] = base + ((tmp >> 0) & mask);
  if length == 1 { return (((length * 32) + 7) / 8); }
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[1] = base + ((tmp >> 0) & mask);
  if length == 2 { return (((length * 32) + 7) / 8); }
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[2] = base + ((tmp >> 0) & mask);
  if length == 3 { return (((length * 32) + 7) / 8); }
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[3] = base + ((tmp >> 0) & mask);
  if length == 4 { return (((length * 32) + 7) / 8); }
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[4] = base + ((tmp >> 0) & mask);
  if length == 5 { return (((length * 32) + 7) / 8); }
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[5] = base + ((tmp >> 0) & mask);
  if length == 6 { return (((length * 32) + 7) / 8); }
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[6] = base + ((tmp >> 0) & mask);
  if length == 7 { return (((length * 32) + 7) / 8); }
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  output[7] = base + ((tmp >> 0) & mask);
  if length == 8 { return (((length * 32) + 7) / 8); }
  unimplemented!()
}
pub fn linsearch32_x(base: u32, input: &[u8], length: u32, value: u32, found: &mut i32) -> u32 {
  if length == 0 { return 0; }
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut i = 0;
  let mut j = 0;
  let mut inittmp = 1;
  let block = 8;
  let mut val = value - base;
  let mask = 4294967295;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 0;
    return 0;
  }
  if length == 1 { return (((length * 32) + 7) / 8); }
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 1;
    return 1;
  }
  if length == 2 { return (((length * 32) + 7) / 8); }
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 2;
    return 2;
  }
  if length == 3 { return (((length * 32) + 7) / 8); }
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 3;
    return 3;
  }
  if length == 4 { return (((length * 32) + 7) / 8); }
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 4;
    return 4;
  }
  if length == 5 { return (((length * 32) + 7) / 8); }
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 5;
    return 5;
  }
  if length == 6 { return (((length * 32) + 7) / 8); }
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 6;
    return 6;
  }
  if length == 7 { return (((length * 32) + 7) / 8); }
  offset += 4;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  if ((tmp >> 0) & mask) == val {
    *found = 7;
    return 7;
  }
  if length == 8 { return (((length * 32) + 7) / 8); }
  unimplemented!()
}
pub fn linsearch1_32(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 1) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 1) & 1) == val {
    *found = 1;
    return 1;
  }
  if ((tmp >> 2) & 1) == val {
    *found = 2;
    return 2;
  }
  if ((tmp >> 3) & 1) == val {
    *found = 3;
    return 3;
  }
  if ((tmp >> 4) & 1) == val {
    *found = 4;
    return 4;
  }
  if ((tmp >> 5) & 1) == val {
    *found = 5;
    return 5;
  }
  if ((tmp >> 6) & 1) == val {
    *found = 6;
    return 6;
  }
  if ((tmp >> 7) & 1) == val {
    *found = 7;
    return 7;
  }
  if ((tmp >> 8) & 1) == val {
    *found = 8;
    return 8;
  }
  if ((tmp >> 9) & 1) == val {
    *found = 9;
    return 9;
  }
  if ((tmp >> 10) & 1) == val {
    *found = 10;
    return 10;
  }
  if ((tmp >> 11) & 1) == val {
    *found = 11;
    return 11;
  }
  if ((tmp >> 12) & 1) == val {
    *found = 12;
    return 12;
  }
  if ((tmp >> 13) & 1) == val {
    *found = 13;
    return 13;
  }
  if ((tmp >> 14) & 1) == val {
    *found = 14;
    return 14;
  }
  if ((tmp >> 15) & 1) == val {
    *found = 15;
    return 15;
  }
  if ((tmp >> 16) & 1) == val {
    *found = 16;
    return 16;
  }
  if ((tmp >> 17) & 1) == val {
    *found = 17;
    return 17;
  }
  if ((tmp >> 18) & 1) == val {
    *found = 18;
    return 18;
  }
  if ((tmp >> 19) & 1) == val {
    *found = 19;
    return 19;
  }
  if ((tmp >> 20) & 1) == val {
    *found = 20;
    return 20;
  }
  if ((tmp >> 21) & 1) == val {
    *found = 21;
    return 21;
  }
  if ((tmp >> 22) & 1) == val {
    *found = 22;
    return 22;
  }
  if ((tmp >> 23) & 1) == val {
    *found = 23;
    return 23;
  }
  if ((tmp >> 24) & 1) == val {
    *found = 24;
    return 24;
  }
  if ((tmp >> 25) & 1) == val {
    *found = 25;
    return 25;
  }
  if ((tmp >> 26) & 1) == val {
    *found = 26;
    return 26;
  }
  if ((tmp >> 27) & 1) == val {
    *found = 27;
    return 27;
  }
  if ((tmp >> 28) & 1) == val {
    *found = 28;
    return 28;
  }
  if ((tmp >> 29) & 1) == val {
    *found = 29;
    return 29;
  }
  if ((tmp >> 30) & 1) == val {
    *found = 30;
    return 30;
  }
  if ((tmp >> 31) & 1) == val {
    *found = 31;
    return 31;
  }
  return offset as u32;
}
pub fn linsearch1_16(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 1) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 1) & 1) == val {
    *found = 1;
    return 1;
  }
  if ((tmp >> 2) & 1) == val {
    *found = 2;
    return 2;
  }
  if ((tmp >> 3) & 1) == val {
    *found = 3;
    return 3;
  }
  if ((tmp >> 4) & 1) == val {
    *found = 4;
    return 4;
  }
  if ((tmp >> 5) & 1) == val {
    *found = 5;
    return 5;
  }
  if ((tmp >> 6) & 1) == val {
    *found = 6;
    return 6;
  }
  if ((tmp >> 7) & 1) == val {
    *found = 7;
    return 7;
  }
  if ((tmp >> 8) & 1) == val {
    *found = 8;
    return 8;
  }
  if ((tmp >> 9) & 1) == val {
    *found = 9;
    return 9;
  }
  if ((tmp >> 10) & 1) == val {
    *found = 10;
    return 10;
  }
  if ((tmp >> 11) & 1) == val {
    *found = 11;
    return 11;
  }
  if ((tmp >> 12) & 1) == val {
    *found = 12;
    return 12;
  }
  if ((tmp >> 13) & 1) == val {
    *found = 13;
    return 13;
  }
  if ((tmp >> 14) & 1) == val {
    *found = 14;
    return 14;
  }
  if ((tmp >> 15) & 1) == val {
    *found = 15;
    return 15;
  }
  return (offset - 2) as u32;
}
pub fn linsearch1_8(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 1) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 1) & 1) == val {
    *found = 1;
    return 1;
  }
  if ((tmp >> 2) & 1) == val {
    *found = 2;
    return 2;
  }
  if ((tmp >> 3) & 1) == val {
    *found = 3;
    return 3;
  }
  if ((tmp >> 4) & 1) == val {
    *found = 4;
    return 4;
  }
  if ((tmp >> 5) & 1) == val {
    *found = 5;
    return 5;
  }
  if ((tmp >> 6) & 1) == val {
    *found = 6;
    return 6;
  }
  if ((tmp >> 7) & 1) == val {
    *found = 7;
    return 7;
  }
  return (offset - 3) as u32;
}
pub fn linsearch2_32(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 3) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 2) & 3) == val {
    *found = 1;
    return 1;
  }
  if ((tmp >> 4) & 3) == val {
    *found = 2;
    return 2;
  }
  if ((tmp >> 6) & 3) == val {
    *found = 3;
    return 3;
  }
  if ((tmp >> 8) & 3) == val {
    *found = 4;
    return 4;
  }
  if ((tmp >> 10) & 3) == val {
    *found = 5;
    return 5;
  }
  if ((tmp >> 12) & 3) == val {
    *found = 6;
    return 6;
  }
  if ((tmp >> 14) & 3) == val {
    *found = 7;
    return 7;
  }
  if ((tmp >> 16) & 3) == val {
    *found = 8;
    return 8;
  }
  if ((tmp >> 18) & 3) == val {
    *found = 9;
    return 9;
  }
  if ((tmp >> 20) & 3) == val {
    *found = 10;
    return 10;
  }
  if ((tmp >> 22) & 3) == val {
    *found = 11;
    return 11;
  }
  if ((tmp >> 24) & 3) == val {
    *found = 12;
    return 12;
  }
  if ((tmp >> 26) & 3) == val {
    *found = 13;
    return 13;
  }
  if ((tmp >> 28) & 3) == val {
    *found = 14;
    return 14;
  }
  if ((tmp >> 30) & 3) == val {
    *found = 15;
    return 15;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 3) == val {
    *found = 16;
    return 16;
  }
  if ((tmp >> 2) & 3) == val {
    *found = 17;
    return 17;
  }
  if ((tmp >> 4) & 3) == val {
    *found = 18;
    return 18;
  }
  if ((tmp >> 6) & 3) == val {
    *found = 19;
    return 19;
  }
  if ((tmp >> 8) & 3) == val {
    *found = 20;
    return 20;
  }
  if ((tmp >> 10) & 3) == val {
    *found = 21;
    return 21;
  }
  if ((tmp >> 12) & 3) == val {
    *found = 22;
    return 22;
  }
  if ((tmp >> 14) & 3) == val {
    *found = 23;
    return 23;
  }
  if ((tmp >> 16) & 3) == val {
    *found = 24;
    return 24;
  }
  if ((tmp >> 18) & 3) == val {
    *found = 25;
    return 25;
  }
  if ((tmp >> 20) & 3) == val {
    *found = 26;
    return 26;
  }
  if ((tmp >> 22) & 3) == val {
    *found = 27;
    return 27;
  }
  if ((tmp >> 24) & 3) == val {
    *found = 28;
    return 28;
  }
  if ((tmp >> 26) & 3) == val {
    *found = 29;
    return 29;
  }
  if ((tmp >> 28) & 3) == val {
    *found = 30;
    return 30;
  }
  if ((tmp >> 30) & 3) == val {
    *found = 31;
    return 31;
  }
  return offset as u32;
}
pub fn linsearch2_16(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 3) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 2) & 3) == val {
    *found = 1;
    return 1;
  }
  if ((tmp >> 4) & 3) == val {
    *found = 2;
    return 2;
  }
  if ((tmp >> 6) & 3) == val {
    *found = 3;
    return 3;
  }
  if ((tmp >> 8) & 3) == val {
    *found = 4;
    return 4;
  }
  if ((tmp >> 10) & 3) == val {
    *found = 5;
    return 5;
  }
  if ((tmp >> 12) & 3) == val {
    *found = 6;
    return 6;
  }
  if ((tmp >> 14) & 3) == val {
    *found = 7;
    return 7;
  }
  if ((tmp >> 16) & 3) == val {
    *found = 8;
    return 8;
  }
  if ((tmp >> 18) & 3) == val {
    *found = 9;
    return 9;
  }
  if ((tmp >> 20) & 3) == val {
    *found = 10;
    return 10;
  }
  if ((tmp >> 22) & 3) == val {
    *found = 11;
    return 11;
  }
  if ((tmp >> 24) & 3) == val {
    *found = 12;
    return 12;
  }
  if ((tmp >> 26) & 3) == val {
    *found = 13;
    return 13;
  }
  if ((tmp >> 28) & 3) == val {
    *found = 14;
    return 14;
  }
  if ((tmp >> 30) & 3) == val {
    *found = 15;
    return 15;
  }
  return offset as u32;
}
pub fn linsearch2_8(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 3) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 2) & 3) == val {
    *found = 1;
    return 1;
  }
  if ((tmp >> 4) & 3) == val {
    *found = 2;
    return 2;
  }
  if ((tmp >> 6) & 3) == val {
    *found = 3;
    return 3;
  }
  if ((tmp >> 8) & 3) == val {
    *found = 4;
    return 4;
  }
  if ((tmp >> 10) & 3) == val {
    *found = 5;
    return 5;
  }
  if ((tmp >> 12) & 3) == val {
    *found = 6;
    return 6;
  }
  if ((tmp >> 14) & 3) == val {
    *found = 7;
    return 7;
  }
  return (offset - 2) as u32;
}
pub fn linsearch3_32(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 7) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 3) & 7) == val {
    *found = 1;
    return 1;
  }
  if ((tmp >> 6) & 7) == val {
    *found = 2;
    return 2;
  }
  if ((tmp >> 9) & 7) == val {
    *found = 3;
    return 3;
  }
  if ((tmp >> 12) & 7) == val {
    *found = 4;
    return 4;
  }
  if ((tmp >> 15) & 7) == val {
    *found = 5;
    return 5;
  }
  if ((tmp >> 18) & 7) == val {
    *found = 6;
    return 6;
  }
  if ((tmp >> 21) & 7) == val {
    *found = 7;
    return 7;
  }
  if ((tmp >> 24) & 7) == val {
    *found = 8;
    return 8;
  }
  if ((tmp >> 27) & 7) == val {
    *found = 9;
    return 9;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1) << (3 - 1)) == val {
    *found = 10;
    return 10;
  }
  tmp = tmp_next;
  if ((tmp >> 1) & 7) == val {
    *found = 11;
    return 11;
  }
  if ((tmp >> 4) & 7) == val {
    *found = 12;
    return 12;
  }
  if ((tmp >> 7) & 7) == val {
    *found = 13;
    return 13;
  }
  if ((tmp >> 10) & 7) == val {
    *found = 14;
    return 14;
  }
  if ((tmp >> 13) & 7) == val {
    *found = 15;
    return 15;
  }
  if ((tmp >> 16) & 7) == val {
    *found = 16;
    return 16;
  }
  if ((tmp >> 19) & 7) == val {
    *found = 17;
    return 17;
  }
  if ((tmp >> 22) & 7) == val {
    *found = 18;
    return 18;
  }
  if ((tmp >> 25) & 7) == val {
    *found = 19;
    return 19;
  }
  if ((tmp >> 28) & 7) == val {
    *found = 20;
    return 20;
  }
  let tmp2 = tmp >> 31;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (3 - 2)) == val {
    *found = 21;
    return 21;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 7) == val {
    *found = 22;
    return 22;
  }
  if ((tmp >> 5) & 7) == val {
    *found = 23;
    return 23;
  }
  if ((tmp >> 8) & 7) == val {
    *found = 24;
    return 24;
  }
  if ((tmp >> 11) & 7) == val {
    *found = 25;
    return 25;
  }
  if ((tmp >> 14) & 7) == val {
    *found = 26;
    return 26;
  }
  if ((tmp >> 17) & 7) == val {
    *found = 27;
    return 27;
  }
  if ((tmp >> 20) & 7) == val {
    *found = 28;
    return 28;
  }
  if ((tmp >> 23) & 7) == val {
    *found = 29;
    return 29;
  }
  if ((tmp >> 26) & 7) == val {
    *found = 30;
    return 30;
  }
  if ((tmp >> 29) & 7) == val {
    *found = 31;
    return 31;
  }
  return offset as u32;
}
pub fn linsearch3_16(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 7) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 3) & 7) == val {
    *found = 1;
    return 1;
  }
  if ((tmp >> 6) & 7) == val {
    *found = 2;
    return 2;
  }
  if ((tmp >> 9) & 7) == val {
    *found = 3;
    return 3;
  }
  if ((tmp >> 12) & 7) == val {
    *found = 4;
    return 4;
  }
  if ((tmp >> 15) & 7) == val {
    *found = 5;
    return 5;
  }
  if ((tmp >> 18) & 7) == val {
    *found = 6;
    return 6;
  }
  if ((tmp >> 21) & 7) == val {
    *found = 7;
    return 7;
  }
  if ((tmp >> 24) & 7) == val {
    *found = 8;
    return 8;
  }
  if ((tmp >> 27) & 7) == val {
    *found = 9;
    return 9;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1) << (3 - 1)) == val {
    *found = 10;
    return 10;
  }
  tmp = tmp_next;
  if ((tmp >> 1) & 7) == val {
    *found = 11;
    return 11;
  }
  if ((tmp >> 4) & 7) == val {
    *found = 12;
    return 12;
  }
  if ((tmp >> 7) & 7) == val {
    *found = 13;
    return 13;
  }
  if ((tmp >> 10) & 7) == val {
    *found = 14;
    return 14;
  }
  if ((tmp >> 13) & 7) == val {
    *found = 15;
    return 15;
  }
  return (offset - 2) as u32;
}
pub fn linsearch3_8(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 7) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 3) & 7) == val {
    *found = 1;
    return 1;
  }
  if ((tmp >> 6) & 7) == val {
    *found = 2;
    return 2;
  }
  if ((tmp >> 9) & 7) == val {
    *found = 3;
    return 3;
  }
  if ((tmp >> 12) & 7) == val {
    *found = 4;
    return 4;
  }
  if ((tmp >> 15) & 7) == val {
    *found = 5;
    return 5;
  }
  if ((tmp >> 18) & 7) == val {
    *found = 6;
    return 6;
  }
  if ((tmp >> 21) & 7) == val {
    *found = 7;
    return 7;
  }
  return (offset - 1) as u32;
}
pub fn linsearch4_32(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 15) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 4) & 15) == val {
    *found = 1;
    return 1;
  }
  if ((tmp >> 8) & 15) == val {
    *found = 2;
    return 2;
  }
  if ((tmp >> 12) & 15) == val {
    *found = 3;
    return 3;
  }
  if ((tmp >> 16) & 15) == val {
    *found = 4;
    return 4;
  }
  if ((tmp >> 20) & 15) == val {
    *found = 5;
    return 5;
  }
  if ((tmp >> 24) & 15) == val {
    *found = 6;
    return 6;
  }
  if ((tmp >> 28) & 15) == val {
    *found = 7;
    return 7;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 15) == val {
    *found = 8;
    return 8;
  }
  if ((tmp >> 4) & 15) == val {
    *found = 9;
    return 9;
  }
  if ((tmp >> 8) & 15) == val {
    *found = 10;
    return 10;
  }
  if ((tmp >> 12) & 15) == val {
    *found = 11;
    return 11;
  }
  if ((tmp >> 16) & 15) == val {
    *found = 12;
    return 12;
  }
  if ((tmp >> 20) & 15) == val {
    *found = 13;
    return 13;
  }
  if ((tmp >> 24) & 15) == val {
    *found = 14;
    return 14;
  }
  if ((tmp >> 28) & 15) == val {
    *found = 15;
    return 15;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 15) == val {
    *found = 16;
    return 16;
  }
  if ((tmp >> 4) & 15) == val {
    *found = 17;
    return 17;
  }
  if ((tmp >> 8) & 15) == val {
    *found = 18;
    return 18;
  }
  if ((tmp >> 12) & 15) == val {
    *found = 19;
    return 19;
  }
  if ((tmp >> 16) & 15) == val {
    *found = 20;
    return 20;
  }
  if ((tmp >> 20) & 15) == val {
    *found = 21;
    return 21;
  }
  if ((tmp >> 24) & 15) == val {
    *found = 22;
    return 22;
  }
  if ((tmp >> 28) & 15) == val {
    *found = 23;
    return 23;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 15) == val {
    *found = 24;
    return 24;
  }
  if ((tmp >> 4) & 15) == val {
    *found = 25;
    return 25;
  }
  if ((tmp >> 8) & 15) == val {
    *found = 26;
    return 26;
  }
  if ((tmp >> 12) & 15) == val {
    *found = 27;
    return 27;
  }
  if ((tmp >> 16) & 15) == val {
    *found = 28;
    return 28;
  }
  if ((tmp >> 20) & 15) == val {
    *found = 29;
    return 29;
  }
  if ((tmp >> 24) & 15) == val {
    *found = 30;
    return 30;
  }
  if ((tmp >> 28) & 15) == val {
    *found = 31;
    return 31;
  }
  return offset as u32;
}
pub fn linsearch4_16(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 15) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 4) & 15) == val {
    *found = 1;
    return 1;
  }
  if ((tmp >> 8) & 15) == val {
    *found = 2;
    return 2;
  }
  if ((tmp >> 12) & 15) == val {
    *found = 3;
    return 3;
  }
  if ((tmp >> 16) & 15) == val {
    *found = 4;
    return 4;
  }
  if ((tmp >> 20) & 15) == val {
    *found = 5;
    return 5;
  }
  if ((tmp >> 24) & 15) == val {
    *found = 6;
    return 6;
  }
  if ((tmp >> 28) & 15) == val {
    *found = 7;
    return 7;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 15) == val {
    *found = 8;
    return 8;
  }
  if ((tmp >> 4) & 15) == val {
    *found = 9;
    return 9;
  }
  if ((tmp >> 8) & 15) == val {
    *found = 10;
    return 10;
  }
  if ((tmp >> 12) & 15) == val {
    *found = 11;
    return 11;
  }
  if ((tmp >> 16) & 15) == val {
    *found = 12;
    return 12;
  }
  if ((tmp >> 20) & 15) == val {
    *found = 13;
    return 13;
  }
  if ((tmp >> 24) & 15) == val {
    *found = 14;
    return 14;
  }
  if ((tmp >> 28) & 15) == val {
    *found = 15;
    return 15;
  }
  return offset as u32;
}
pub fn linsearch4_8(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 15) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 4) & 15) == val {
    *found = 1;
    return 1;
  }
  if ((tmp >> 8) & 15) == val {
    *found = 2;
    return 2;
  }
  if ((tmp >> 12) & 15) == val {
    *found = 3;
    return 3;
  }
  if ((tmp >> 16) & 15) == val {
    *found = 4;
    return 4;
  }
  if ((tmp >> 20) & 15) == val {
    *found = 5;
    return 5;
  }
  if ((tmp >> 24) & 15) == val {
    *found = 6;
    return 6;
  }
  if ((tmp >> 28) & 15) == val {
    *found = 7;
    return 7;
  }
  return offset as u32;
}
pub fn linsearch5_32(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 31) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 5) & 31) == val {
    *found = 1;
    return 1;
  }
  if ((tmp >> 10) & 31) == val {
    *found = 2;
    return 2;
  }
  if ((tmp >> 15) & 31) == val {
    *found = 3;
    return 3;
  }
  if ((tmp >> 20) & 31) == val {
    *found = 4;
    return 4;
  }
  if ((tmp >> 25) & 31) == val {
    *found = 5;
    return 5;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 7) << (5 - 3)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  if ((tmp >> 3) & 31) == val {
    *found = 7;
    return 7;
  }
  if ((tmp >> 8) & 31) == val {
    *found = 8;
    return 8;
  }
  if ((tmp >> 13) & 31) == val {
    *found = 9;
    return 9;
  }
  if ((tmp >> 18) & 31) == val {
    *found = 10;
    return 10;
  }
  if ((tmp >> 23) & 31) == val {
    *found = 11;
    return 11;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1) << (5 - 1)) == val {
    *found = 12;
    return 12;
  }
  tmp = tmp_next;
  if ((tmp >> 1) & 31) == val {
    *found = 13;
    return 13;
  }
  if ((tmp >> 6) & 31) == val {
    *found = 14;
    return 14;
  }
  if ((tmp >> 11) & 31) == val {
    *found = 15;
    return 15;
  }
  if ((tmp >> 16) & 31) == val {
    *found = 16;
    return 16;
  }
  if ((tmp >> 21) & 31) == val {
    *found = 17;
    return 17;
  }
  if ((tmp >> 26) & 31) == val {
    *found = 18;
    return 18;
  }
  let tmp2 = tmp >> 31;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (5 - 4)) == val {
    *found = 19;
    return 19;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 31) == val {
    *found = 20;
    return 20;
  }
  if ((tmp >> 9) & 31) == val {
    *found = 21;
    return 21;
  }
  if ((tmp >> 14) & 31) == val {
    *found = 22;
    return 22;
  }
  if ((tmp >> 19) & 31) == val {
    *found = 23;
    return 23;
  }
  if ((tmp >> 24) & 31) == val {
    *found = 24;
    return 24;
  }
  let tmp2 = tmp >> 29;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (5 - 2)) == val {
    *found = 25;
    return 25;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 31) == val {
    *found = 26;
    return 26;
  }
  if ((tmp >> 7) & 31) == val {
    *found = 27;
    return 27;
  }
  if ((tmp >> 12) & 31) == val {
    *found = 28;
    return 28;
  }
  if ((tmp >> 17) & 31) == val {
    *found = 29;
    return 29;
  }
  if ((tmp >> 22) & 31) == val {
    *found = 30;
    return 30;
  }
  if ((tmp >> 27) & 31) == val {
    *found = 31;
    return 31;
  }
  return offset as u32;
}
pub fn linsearch5_16(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 31) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 5) & 31) == val {
    *found = 1;
    return 1;
  }
  if ((tmp >> 10) & 31) == val {
    *found = 2;
    return 2;
  }
  if ((tmp >> 15) & 31) == val {
    *found = 3;
    return 3;
  }
  if ((tmp >> 20) & 31) == val {
    *found = 4;
    return 4;
  }
  if ((tmp >> 25) & 31) == val {
    *found = 5;
    return 5;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 7) << (5 - 3)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  if ((tmp >> 3) & 31) == val {
    *found = 7;
    return 7;
  }
  if ((tmp >> 8) & 31) == val {
    *found = 8;
    return 8;
  }
  if ((tmp >> 13) & 31) == val {
    *found = 9;
    return 9;
  }
  if ((tmp >> 18) & 31) == val {
    *found = 10;
    return 10;
  }
  if ((tmp >> 23) & 31) == val {
    *found = 11;
    return 11;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1) << (5 - 1)) == val {
    *found = 12;
    return 12;
  }
  tmp = tmp_next;
  if ((tmp >> 1) & 31) == val {
    *found = 13;
    return 13;
  }
  if ((tmp >> 6) & 31) == val {
    *found = 14;
    return 14;
  }
  if ((tmp >> 11) & 31) == val {
    *found = 15;
    return 15;
  }
  return (offset - 2) as u32;
}
pub fn linsearch5_8(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 31) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 5) & 31) == val {
    *found = 1;
    return 1;
  }
  if ((tmp >> 10) & 31) == val {
    *found = 2;
    return 2;
  }
  if ((tmp >> 15) & 31) == val {
    *found = 3;
    return 3;
  }
  if ((tmp >> 20) & 31) == val {
    *found = 4;
    return 4;
  }
  if ((tmp >> 25) & 31) == val {
    *found = 5;
    return 5;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 7) << (5 - 3)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  if ((tmp >> 3) & 31) == val {
    *found = 7;
    return 7;
  }
  return (offset - 3) as u32;
}
pub fn linsearch6_32(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 63) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 6) & 63) == val {
    *found = 1;
    return 1;
  }
  if ((tmp >> 12) & 63) == val {
    *found = 2;
    return 2;
  }
  if ((tmp >> 18) & 63) == val {
    *found = 3;
    return 3;
  }
  if ((tmp >> 24) & 63) == val {
    *found = 4;
    return 4;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (6 - 4)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 63) == val {
    *found = 6;
    return 6;
  }
  if ((tmp >> 10) & 63) == val {
    *found = 7;
    return 7;
  }
  if ((tmp >> 16) & 63) == val {
    *found = 8;
    return 8;
  }
  if ((tmp >> 22) & 63) == val {
    *found = 9;
    return 9;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (6 - 2)) == val {
    *found = 10;
    return 10;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 63) == val {
    *found = 11;
    return 11;
  }
  if ((tmp >> 8) & 63) == val {
    *found = 12;
    return 12;
  }
  if ((tmp >> 14) & 63) == val {
    *found = 13;
    return 13;
  }
  if ((tmp >> 20) & 63) == val {
    *found = 14;
    return 14;
  }
  if ((tmp >> 26) & 63) == val {
    *found = 15;
    return 15;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 63) == val {
    *found = 16;
    return 16;
  }
  if ((tmp >> 6) & 63) == val {
    *found = 17;
    return 17;
  }
  if ((tmp >> 12) & 63) == val {
    *found = 18;
    return 18;
  }
  if ((tmp >> 18) & 63) == val {
    *found = 19;
    return 19;
  }
  if ((tmp >> 24) & 63) == val {
    *found = 20;
    return 20;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (6 - 4)) == val {
    *found = 21;
    return 21;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 63) == val {
    *found = 22;
    return 22;
  }
  if ((tmp >> 10) & 63) == val {
    *found = 23;
    return 23;
  }
  if ((tmp >> 16) & 63) == val {
    *found = 24;
    return 24;
  }
  if ((tmp >> 22) & 63) == val {
    *found = 25;
    return 25;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (6 - 2)) == val {
    *found = 26;
    return 26;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 63) == val {
    *found = 27;
    return 27;
  }
  if ((tmp >> 8) & 63) == val {
    *found = 28;
    return 28;
  }
  if ((tmp >> 14) & 63) == val {
    *found = 29;
    return 29;
  }
  if ((tmp >> 20) & 63) == val {
    *found = 30;
    return 30;
  }
  if ((tmp >> 26) & 63) == val {
    *found = 31;
    return 31;
  }
  return offset as u32;
}
pub fn linsearch6_16(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 63) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 6) & 63) == val {
    *found = 1;
    return 1;
  }
  if ((tmp >> 12) & 63) == val {
    *found = 2;
    return 2;
  }
  if ((tmp >> 18) & 63) == val {
    *found = 3;
    return 3;
  }
  if ((tmp >> 24) & 63) == val {
    *found = 4;
    return 4;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (6 - 4)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 63) == val {
    *found = 6;
    return 6;
  }
  if ((tmp >> 10) & 63) == val {
    *found = 7;
    return 7;
  }
  if ((tmp >> 16) & 63) == val {
    *found = 8;
    return 8;
  }
  if ((tmp >> 22) & 63) == val {
    *found = 9;
    return 9;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (6 - 2)) == val {
    *found = 10;
    return 10;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 63) == val {
    *found = 11;
    return 11;
  }
  if ((tmp >> 8) & 63) == val {
    *found = 12;
    return 12;
  }
  if ((tmp >> 14) & 63) == val {
    *found = 13;
    return 13;
  }
  if ((tmp >> 20) & 63) == val {
    *found = 14;
    return 14;
  }
  if ((tmp >> 26) & 63) == val {
    *found = 15;
    return 15;
  }
  return offset as u32;
}
pub fn linsearch6_8(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 63) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 6) & 63) == val {
    *found = 1;
    return 1;
  }
  if ((tmp >> 12) & 63) == val {
    *found = 2;
    return 2;
  }
  if ((tmp >> 18) & 63) == val {
    *found = 3;
    return 3;
  }
  if ((tmp >> 24) & 63) == val {
    *found = 4;
    return 4;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (6 - 4)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 63) == val {
    *found = 6;
    return 6;
  }
  if ((tmp >> 10) & 63) == val {
    *found = 7;
    return 7;
  }
  return (offset - 2) as u32;
}
pub fn linsearch7_32(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 127) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 7) & 127) == val {
    *found = 1;
    return 1;
  }
  if ((tmp >> 14) & 127) == val {
    *found = 2;
    return 2;
  }
  if ((tmp >> 21) & 127) == val {
    *found = 3;
    return 3;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 7) << (7 - 3)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  if ((tmp >> 3) & 127) == val {
    *found = 5;
    return 5;
  }
  if ((tmp >> 10) & 127) == val {
    *found = 6;
    return 6;
  }
  if ((tmp >> 17) & 127) == val {
    *found = 7;
    return 7;
  }
  if ((tmp >> 24) & 127) == val {
    *found = 8;
    return 8;
  }
  let tmp2 = tmp >> 31;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (7 - 6)) == val {
    *found = 9;
    return 9;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 127) == val {
    *found = 10;
    return 10;
  }
  if ((tmp >> 13) & 127) == val {
    *found = 11;
    return 11;
  }
  if ((tmp >> 20) & 127) == val {
    *found = 12;
    return 12;
  }
  let tmp2 = tmp >> 27;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (7 - 2)) == val {
    *found = 13;
    return 13;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 127) == val {
    *found = 14;
    return 14;
  }
  if ((tmp >> 9) & 127) == val {
    *found = 15;
    return 15;
  }
  if ((tmp >> 16) & 127) == val {
    *found = 16;
    return 16;
  }
  if ((tmp >> 23) & 127) == val {
    *found = 17;
    return 17;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 31) << (7 - 5)) == val {
    *found = 18;
    return 18;
  }
  tmp = tmp_next;
  if ((tmp >> 5) & 127) == val {
    *found = 19;
    return 19;
  }
  if ((tmp >> 12) & 127) == val {
    *found = 20;
    return 20;
  }
  if ((tmp >> 19) & 127) == val {
    *found = 21;
    return 21;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1) << (7 - 1)) == val {
    *found = 22;
    return 22;
  }
  tmp = tmp_next;
  if ((tmp >> 1) & 127) == val {
    *found = 23;
    return 23;
  }
  if ((tmp >> 8) & 127) == val {
    *found = 24;
    return 24;
  }
  if ((tmp >> 15) & 127) == val {
    *found = 25;
    return 25;
  }
  if ((tmp >> 22) & 127) == val {
    *found = 26;
    return 26;
  }
  let tmp2 = tmp >> 29;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (7 - 4)) == val {
    *found = 27;
    return 27;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 127) == val {
    *found = 28;
    return 28;
  }
  if ((tmp >> 11) & 127) == val {
    *found = 29;
    return 29;
  }
  if ((tmp >> 18) & 127) == val {
    *found = 30;
    return 30;
  }
  if ((tmp >> 25) & 127) == val {
    *found = 31;
    return 31;
  }
  return offset as u32;
}
pub fn linsearch7_16(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 127) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 7) & 127) == val {
    *found = 1;
    return 1;
  }
  if ((tmp >> 14) & 127) == val {
    *found = 2;
    return 2;
  }
  if ((tmp >> 21) & 127) == val {
    *found = 3;
    return 3;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 7) << (7 - 3)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  if ((tmp >> 3) & 127) == val {
    *found = 5;
    return 5;
  }
  if ((tmp >> 10) & 127) == val {
    *found = 6;
    return 6;
  }
  if ((tmp >> 17) & 127) == val {
    *found = 7;
    return 7;
  }
  if ((tmp >> 24) & 127) == val {
    *found = 8;
    return 8;
  }
  let tmp2 = tmp >> 31;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (7 - 6)) == val {
    *found = 9;
    return 9;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 127) == val {
    *found = 10;
    return 10;
  }
  if ((tmp >> 13) & 127) == val {
    *found = 11;
    return 11;
  }
  if ((tmp >> 20) & 127) == val {
    *found = 12;
    return 12;
  }
  let tmp2 = tmp >> 27;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (7 - 2)) == val {
    *found = 13;
    return 13;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 127) == val {
    *found = 14;
    return 14;
  }
  if ((tmp >> 9) & 127) == val {
    *found = 15;
    return 15;
  }
  return (offset - 2) as u32;
}
pub fn linsearch7_8(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 127) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 7) & 127) == val {
    *found = 1;
    return 1;
  }
  if ((tmp >> 14) & 127) == val {
    *found = 2;
    return 2;
  }
  if ((tmp >> 21) & 127) == val {
    *found = 3;
    return 3;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 7) << (7 - 3)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  if ((tmp >> 3) & 127) == val {
    *found = 5;
    return 5;
  }
  if ((tmp >> 10) & 127) == val {
    *found = 6;
    return 6;
  }
  if ((tmp >> 17) & 127) == val {
    *found = 7;
    return 7;
  }
  return (offset - 1) as u32;
}
pub fn linsearch8_32(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 255) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 8) & 255) == val {
    *found = 1;
    return 1;
  }
  if ((tmp >> 16) & 255) == val {
    *found = 2;
    return 2;
  }
  if ((tmp >> 24) & 255) == val {
    *found = 3;
    return 3;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 255) == val {
    *found = 4;
    return 4;
  }
  if ((tmp >> 8) & 255) == val {
    *found = 5;
    return 5;
  }
  if ((tmp >> 16) & 255) == val {
    *found = 6;
    return 6;
  }
  if ((tmp >> 24) & 255) == val {
    *found = 7;
    return 7;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 255) == val {
    *found = 8;
    return 8;
  }
  if ((tmp >> 8) & 255) == val {
    *found = 9;
    return 9;
  }
  if ((tmp >> 16) & 255) == val {
    *found = 10;
    return 10;
  }
  if ((tmp >> 24) & 255) == val {
    *found = 11;
    return 11;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 255) == val {
    *found = 12;
    return 12;
  }
  if ((tmp >> 8) & 255) == val {
    *found = 13;
    return 13;
  }
  if ((tmp >> 16) & 255) == val {
    *found = 14;
    return 14;
  }
  if ((tmp >> 24) & 255) == val {
    *found = 15;
    return 15;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 255) == val {
    *found = 16;
    return 16;
  }
  if ((tmp >> 8) & 255) == val {
    *found = 17;
    return 17;
  }
  if ((tmp >> 16) & 255) == val {
    *found = 18;
    return 18;
  }
  if ((tmp >> 24) & 255) == val {
    *found = 19;
    return 19;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 255) == val {
    *found = 20;
    return 20;
  }
  if ((tmp >> 8) & 255) == val {
    *found = 21;
    return 21;
  }
  if ((tmp >> 16) & 255) == val {
    *found = 22;
    return 22;
  }
  if ((tmp >> 24) & 255) == val {
    *found = 23;
    return 23;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 255) == val {
    *found = 24;
    return 24;
  }
  if ((tmp >> 8) & 255) == val {
    *found = 25;
    return 25;
  }
  if ((tmp >> 16) & 255) == val {
    *found = 26;
    return 26;
  }
  if ((tmp >> 24) & 255) == val {
    *found = 27;
    return 27;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 255) == val {
    *found = 28;
    return 28;
  }
  if ((tmp >> 8) & 255) == val {
    *found = 29;
    return 29;
  }
  if ((tmp >> 16) & 255) == val {
    *found = 30;
    return 30;
  }
  if ((tmp >> 24) & 255) == val {
    *found = 31;
    return 31;
  }
  return offset as u32;
}
pub fn linsearch8_16(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 255) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 8) & 255) == val {
    *found = 1;
    return 1;
  }
  if ((tmp >> 16) & 255) == val {
    *found = 2;
    return 2;
  }
  if ((tmp >> 24) & 255) == val {
    *found = 3;
    return 3;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 255) == val {
    *found = 4;
    return 4;
  }
  if ((tmp >> 8) & 255) == val {
    *found = 5;
    return 5;
  }
  if ((tmp >> 16) & 255) == val {
    *found = 6;
    return 6;
  }
  if ((tmp >> 24) & 255) == val {
    *found = 7;
    return 7;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 255) == val {
    *found = 8;
    return 8;
  }
  if ((tmp >> 8) & 255) == val {
    *found = 9;
    return 9;
  }
  if ((tmp >> 16) & 255) == val {
    *found = 10;
    return 10;
  }
  if ((tmp >> 24) & 255) == val {
    *found = 11;
    return 11;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 255) == val {
    *found = 12;
    return 12;
  }
  if ((tmp >> 8) & 255) == val {
    *found = 13;
    return 13;
  }
  if ((tmp >> 16) & 255) == val {
    *found = 14;
    return 14;
  }
  if ((tmp >> 24) & 255) == val {
    *found = 15;
    return 15;
  }
  return offset as u32;
}
pub fn linsearch8_8(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 255) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 8) & 255) == val {
    *found = 1;
    return 1;
  }
  if ((tmp >> 16) & 255) == val {
    *found = 2;
    return 2;
  }
  if ((tmp >> 24) & 255) == val {
    *found = 3;
    return 3;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 255) == val {
    *found = 4;
    return 4;
  }
  if ((tmp >> 8) & 255) == val {
    *found = 5;
    return 5;
  }
  if ((tmp >> 16) & 255) == val {
    *found = 6;
    return 6;
  }
  if ((tmp >> 24) & 255) == val {
    *found = 7;
    return 7;
  }
  return offset as u32;
}
pub fn linsearch9_32(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 511) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 9) & 511) == val {
    *found = 1;
    return 1;
  }
  if ((tmp >> 18) & 511) == val {
    *found = 2;
    return 2;
  }
  let tmp2 = tmp >> 27;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (9 - 4)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 511) == val {
    *found = 4;
    return 4;
  }
  if ((tmp >> 13) & 511) == val {
    *found = 5;
    return 5;
  }
  if ((tmp >> 22) & 511) == val {
    *found = 6;
    return 6;
  }
  let tmp2 = tmp >> 31;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (9 - 8)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 511) == val {
    *found = 8;
    return 8;
  }
  if ((tmp >> 17) & 511) == val {
    *found = 9;
    return 9;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 7) << (9 - 3)) == val {
    *found = 10;
    return 10;
  }
  tmp = tmp_next;
  if ((tmp >> 3) & 511) == val {
    *found = 11;
    return 11;
  }
  if ((tmp >> 12) & 511) == val {
    *found = 12;
    return 12;
  }
  if ((tmp >> 21) & 511) == val {
    *found = 13;
    return 13;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 127) << (9 - 7)) == val {
    *found = 14;
    return 14;
  }
  tmp = tmp_next;
  if ((tmp >> 7) & 511) == val {
    *found = 15;
    return 15;
  }
  if ((tmp >> 16) & 511) == val {
    *found = 16;
    return 16;
  }
  let tmp2 = tmp >> 25;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (9 - 2)) == val {
    *found = 17;
    return 17;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 511) == val {
    *found = 18;
    return 18;
  }
  if ((tmp >> 11) & 511) == val {
    *found = 19;
    return 19;
  }
  if ((tmp >> 20) & 511) == val {
    *found = 20;
    return 20;
  }
  let tmp2 = tmp >> 29;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (9 - 6)) == val {
    *found = 21;
    return 21;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 511) == val {
    *found = 22;
    return 22;
  }
  if ((tmp >> 15) & 511) == val {
    *found = 23;
    return 23;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1) << (9 - 1)) == val {
    *found = 24;
    return 24;
  }
  tmp = tmp_next;
  if ((tmp >> 1) & 511) == val {
    *found = 25;
    return 25;
  }
  if ((tmp >> 10) & 511) == val {
    *found = 26;
    return 26;
  }
  if ((tmp >> 19) & 511) == val {
    *found = 27;
    return 27;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 31) << (9 - 5)) == val {
    *found = 28;
    return 28;
  }
  tmp = tmp_next;
  if ((tmp >> 5) & 511) == val {
    *found = 29;
    return 29;
  }
  if ((tmp >> 14) & 511) == val {
    *found = 30;
    return 30;
  }
  if ((tmp >> 23) & 511) == val {
    *found = 31;
    return 31;
  }
  return offset as u32;
}
pub fn linsearch9_16(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 511) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 9) & 511) == val {
    *found = 1;
    return 1;
  }
  if ((tmp >> 18) & 511) == val {
    *found = 2;
    return 2;
  }
  let tmp2 = tmp >> 27;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (9 - 4)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 511) == val {
    *found = 4;
    return 4;
  }
  if ((tmp >> 13) & 511) == val {
    *found = 5;
    return 5;
  }
  if ((tmp >> 22) & 511) == val {
    *found = 6;
    return 6;
  }
  let tmp2 = tmp >> 31;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (9 - 8)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 511) == val {
    *found = 8;
    return 8;
  }
  if ((tmp >> 17) & 511) == val {
    *found = 9;
    return 9;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 7) << (9 - 3)) == val {
    *found = 10;
    return 10;
  }
  tmp = tmp_next;
  if ((tmp >> 3) & 511) == val {
    *found = 11;
    return 11;
  }
  if ((tmp >> 12) & 511) == val {
    *found = 12;
    return 12;
  }
  if ((tmp >> 21) & 511) == val {
    *found = 13;
    return 13;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 127) << (9 - 7)) == val {
    *found = 14;
    return 14;
  }
  tmp = tmp_next;
  if ((tmp >> 7) & 511) == val {
    *found = 15;
    return 15;
  }
  return (offset - 2) as u32;
}
pub fn linsearch9_8(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 511) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 9) & 511) == val {
    *found = 1;
    return 1;
  }
  if ((tmp >> 18) & 511) == val {
    *found = 2;
    return 2;
  }
  let tmp2 = tmp >> 27;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (9 - 4)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 511) == val {
    *found = 4;
    return 4;
  }
  if ((tmp >> 13) & 511) == val {
    *found = 5;
    return 5;
  }
  if ((tmp >> 22) & 511) == val {
    *found = 6;
    return 6;
  }
  let tmp2 = tmp >> 31;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (9 - 8)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  return (offset - 3) as u32;
}
pub fn linsearch10_32(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 1023) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 10) & 1023) == val {
    *found = 1;
    return 1;
  }
  if ((tmp >> 20) & 1023) == val {
    *found = 2;
    return 2;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (10 - 8)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 1023) == val {
    *found = 4;
    return 4;
  }
  if ((tmp >> 18) & 1023) == val {
    *found = 5;
    return 5;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (10 - 6)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 1023) == val {
    *found = 7;
    return 7;
  }
  if ((tmp >> 16) & 1023) == val {
    *found = 8;
    return 8;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (10 - 4)) == val {
    *found = 9;
    return 9;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 1023) == val {
    *found = 10;
    return 10;
  }
  if ((tmp >> 14) & 1023) == val {
    *found = 11;
    return 11;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (10 - 2)) == val {
    *found = 12;
    return 12;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 1023) == val {
    *found = 13;
    return 13;
  }
  if ((tmp >> 12) & 1023) == val {
    *found = 14;
    return 14;
  }
  if ((tmp >> 22) & 1023) == val {
    *found = 15;
    return 15;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 1023) == val {
    *found = 16;
    return 16;
  }
  if ((tmp >> 10) & 1023) == val {
    *found = 17;
    return 17;
  }
  if ((tmp >> 20) & 1023) == val {
    *found = 18;
    return 18;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (10 - 8)) == val {
    *found = 19;
    return 19;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 1023) == val {
    *found = 20;
    return 20;
  }
  if ((tmp >> 18) & 1023) == val {
    *found = 21;
    return 21;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (10 - 6)) == val {
    *found = 22;
    return 22;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 1023) == val {
    *found = 23;
    return 23;
  }
  if ((tmp >> 16) & 1023) == val {
    *found = 24;
    return 24;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (10 - 4)) == val {
    *found = 25;
    return 25;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 1023) == val {
    *found = 26;
    return 26;
  }
  if ((tmp >> 14) & 1023) == val {
    *found = 27;
    return 27;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (10 - 2)) == val {
    *found = 28;
    return 28;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 1023) == val {
    *found = 29;
    return 29;
  }
  if ((tmp >> 12) & 1023) == val {
    *found = 30;
    return 30;
  }
  if ((tmp >> 22) & 1023) == val {
    *found = 31;
    return 31;
  }
  return offset as u32;
}
pub fn linsearch10_16(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 1023) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 10) & 1023) == val {
    *found = 1;
    return 1;
  }
  if ((tmp >> 20) & 1023) == val {
    *found = 2;
    return 2;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (10 - 8)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 1023) == val {
    *found = 4;
    return 4;
  }
  if ((tmp >> 18) & 1023) == val {
    *found = 5;
    return 5;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (10 - 6)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 1023) == val {
    *found = 7;
    return 7;
  }
  if ((tmp >> 16) & 1023) == val {
    *found = 8;
    return 8;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (10 - 4)) == val {
    *found = 9;
    return 9;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 1023) == val {
    *found = 10;
    return 10;
  }
  if ((tmp >> 14) & 1023) == val {
    *found = 11;
    return 11;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (10 - 2)) == val {
    *found = 12;
    return 12;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 1023) == val {
    *found = 13;
    return 13;
  }
  if ((tmp >> 12) & 1023) == val {
    *found = 14;
    return 14;
  }
  if ((tmp >> 22) & 1023) == val {
    *found = 15;
    return 15;
  }
  return offset as u32;
}
pub fn linsearch10_8(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 1023) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 10) & 1023) == val {
    *found = 1;
    return 1;
  }
  if ((tmp >> 20) & 1023) == val {
    *found = 2;
    return 2;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (10 - 8)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 1023) == val {
    *found = 4;
    return 4;
  }
  if ((tmp >> 18) & 1023) == val {
    *found = 5;
    return 5;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (10 - 6)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 1023) == val {
    *found = 7;
    return 7;
  }
  return (offset - 2) as u32;
}
pub fn linsearch11_32(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 2047) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 11) & 2047) == val {
    *found = 1;
    return 1;
  }
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1) << (11 - 1)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  if ((tmp >> 1) & 2047) == val {
    *found = 3;
    return 3;
  }
  if ((tmp >> 12) & 2047) == val {
    *found = 4;
    return 4;
  }
  let tmp2 = tmp >> 23;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (11 - 2)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 2047) == val {
    *found = 6;
    return 6;
  }
  if ((tmp >> 13) & 2047) == val {
    *found = 7;
    return 7;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 7) << (11 - 3)) == val {
    *found = 8;
    return 8;
  }
  tmp = tmp_next;
  if ((tmp >> 3) & 2047) == val {
    *found = 9;
    return 9;
  }
  if ((tmp >> 14) & 2047) == val {
    *found = 10;
    return 10;
  }
  let tmp2 = tmp >> 25;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (11 - 4)) == val {
    *found = 11;
    return 11;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 2047) == val {
    *found = 12;
    return 12;
  }
  if ((tmp >> 15) & 2047) == val {
    *found = 13;
    return 13;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 31) << (11 - 5)) == val {
    *found = 14;
    return 14;
  }
  tmp = tmp_next;
  if ((tmp >> 5) & 2047) == val {
    *found = 15;
    return 15;
  }
  if ((tmp >> 16) & 2047) == val {
    *found = 16;
    return 16;
  }
  let tmp2 = tmp >> 27;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (11 - 6)) == val {
    *found = 17;
    return 17;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 2047) == val {
    *found = 18;
    return 18;
  }
  if ((tmp >> 17) & 2047) == val {
    *found = 19;
    return 19;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 127) << (11 - 7)) == val {
    *found = 20;
    return 20;
  }
  tmp = tmp_next;
  if ((tmp >> 7) & 2047) == val {
    *found = 21;
    return 21;
  }
  if ((tmp >> 18) & 2047) == val {
    *found = 22;
    return 22;
  }
  let tmp2 = tmp >> 29;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (11 - 8)) == val {
    *found = 23;
    return 23;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 2047) == val {
    *found = 24;
    return 24;
  }
  if ((tmp >> 19) & 2047) == val {
    *found = 25;
    return 25;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 511) << (11 - 9)) == val {
    *found = 26;
    return 26;
  }
  tmp = tmp_next;
  if ((tmp >> 9) & 2047) == val {
    *found = 27;
    return 27;
  }
  if ((tmp >> 20) & 2047) == val {
    *found = 28;
    return 28;
  }
  let tmp2 = tmp >> 31;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1023) << (11 - 10)) == val {
    *found = 29;
    return 29;
  }
  tmp = tmp_next;
  if ((tmp >> 10) & 2047) == val {
    *found = 30;
    return 30;
  }
  if ((tmp >> 21) & 2047) == val {
    *found = 31;
    return 31;
  }
  return offset as u32;
}
pub fn linsearch11_16(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 2047) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 11) & 2047) == val {
    *found = 1;
    return 1;
  }
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1) << (11 - 1)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  if ((tmp >> 1) & 2047) == val {
    *found = 3;
    return 3;
  }
  if ((tmp >> 12) & 2047) == val {
    *found = 4;
    return 4;
  }
  let tmp2 = tmp >> 23;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (11 - 2)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 2047) == val {
    *found = 6;
    return 6;
  }
  if ((tmp >> 13) & 2047) == val {
    *found = 7;
    return 7;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 7) << (11 - 3)) == val {
    *found = 8;
    return 8;
  }
  tmp = tmp_next;
  if ((tmp >> 3) & 2047) == val {
    *found = 9;
    return 9;
  }
  if ((tmp >> 14) & 2047) == val {
    *found = 10;
    return 10;
  }
  let tmp2 = tmp >> 25;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (11 - 4)) == val {
    *found = 11;
    return 11;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 2047) == val {
    *found = 12;
    return 12;
  }
  if ((tmp >> 15) & 2047) == val {
    *found = 13;
    return 13;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 31) << (11 - 5)) == val {
    *found = 14;
    return 14;
  }
  tmp = tmp_next;
  if ((tmp >> 5) & 2047) == val {
    *found = 15;
    return 15;
  }
  return (offset - 2) as u32;
}
pub fn linsearch11_8(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 2047) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 11) & 2047) == val {
    *found = 1;
    return 1;
  }
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1) << (11 - 1)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  if ((tmp >> 1) & 2047) == val {
    *found = 3;
    return 3;
  }
  if ((tmp >> 12) & 2047) == val {
    *found = 4;
    return 4;
  }
  let tmp2 = tmp >> 23;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (11 - 2)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 2047) == val {
    *found = 6;
    return 6;
  }
  if ((tmp >> 13) & 2047) == val {
    *found = 7;
    return 7;
  }
  return (offset - 1) as u32;
}
pub fn linsearch12_32(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 4095) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 12) & 4095) == val {
    *found = 1;
    return 1;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (12 - 4)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 4095) == val {
    *found = 3;
    return 3;
  }
  if ((tmp >> 16) & 4095) == val {
    *found = 4;
    return 4;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (12 - 8)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 4095) == val {
    *found = 6;
    return 6;
  }
  if ((tmp >> 20) & 4095) == val {
    *found = 7;
    return 7;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 4095) == val {
    *found = 8;
    return 8;
  }
  if ((tmp >> 12) & 4095) == val {
    *found = 9;
    return 9;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (12 - 4)) == val {
    *found = 10;
    return 10;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 4095) == val {
    *found = 11;
    return 11;
  }
  if ((tmp >> 16) & 4095) == val {
    *found = 12;
    return 12;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (12 - 8)) == val {
    *found = 13;
    return 13;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 4095) == val {
    *found = 14;
    return 14;
  }
  if ((tmp >> 20) & 4095) == val {
    *found = 15;
    return 15;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 4095) == val {
    *found = 16;
    return 16;
  }
  if ((tmp >> 12) & 4095) == val {
    *found = 17;
    return 17;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (12 - 4)) == val {
    *found = 18;
    return 18;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 4095) == val {
    *found = 19;
    return 19;
  }
  if ((tmp >> 16) & 4095) == val {
    *found = 20;
    return 20;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (12 - 8)) == val {
    *found = 21;
    return 21;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 4095) == val {
    *found = 22;
    return 22;
  }
  if ((tmp >> 20) & 4095) == val {
    *found = 23;
    return 23;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 4095) == val {
    *found = 24;
    return 24;
  }
  if ((tmp >> 12) & 4095) == val {
    *found = 25;
    return 25;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (12 - 4)) == val {
    *found = 26;
    return 26;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 4095) == val {
    *found = 27;
    return 27;
  }
  if ((tmp >> 16) & 4095) == val {
    *found = 28;
    return 28;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (12 - 8)) == val {
    *found = 29;
    return 29;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 4095) == val {
    *found = 30;
    return 30;
  }
  if ((tmp >> 20) & 4095) == val {
    *found = 31;
    return 31;
  }
  return offset as u32;
}
pub fn linsearch12_16(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 4095) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 12) & 4095) == val {
    *found = 1;
    return 1;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (12 - 4)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 4095) == val {
    *found = 3;
    return 3;
  }
  if ((tmp >> 16) & 4095) == val {
    *found = 4;
    return 4;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (12 - 8)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 4095) == val {
    *found = 6;
    return 6;
  }
  if ((tmp >> 20) & 4095) == val {
    *found = 7;
    return 7;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 4095) == val {
    *found = 8;
    return 8;
  }
  if ((tmp >> 12) & 4095) == val {
    *found = 9;
    return 9;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (12 - 4)) == val {
    *found = 10;
    return 10;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 4095) == val {
    *found = 11;
    return 11;
  }
  if ((tmp >> 16) & 4095) == val {
    *found = 12;
    return 12;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (12 - 8)) == val {
    *found = 13;
    return 13;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 4095) == val {
    *found = 14;
    return 14;
  }
  if ((tmp >> 20) & 4095) == val {
    *found = 15;
    return 15;
  }
  return offset as u32;
}
pub fn linsearch12_8(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 4095) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 12) & 4095) == val {
    *found = 1;
    return 1;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (12 - 4)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 4095) == val {
    *found = 3;
    return 3;
  }
  if ((tmp >> 16) & 4095) == val {
    *found = 4;
    return 4;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (12 - 8)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 4095) == val {
    *found = 6;
    return 6;
  }
  if ((tmp >> 20) & 4095) == val {
    *found = 7;
    return 7;
  }
  return offset as u32;
}
pub fn linsearch13_32(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 8191) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 13) & 8191) == val {
    *found = 1;
    return 1;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 127) << (13 - 7)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  if ((tmp >> 7) & 8191) == val {
    *found = 3;
    return 3;
  }
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1) << (13 - 1)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  if ((tmp >> 1) & 8191) == val {
    *found = 5;
    return 5;
  }
  if ((tmp >> 14) & 8191) == val {
    *found = 6;
    return 6;
  }
  let tmp2 = tmp >> 27;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (13 - 8)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 8191) == val {
    *found = 8;
    return 8;
  }
  let tmp2 = tmp >> 21;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (13 - 2)) == val {
    *found = 9;
    return 9;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 8191) == val {
    *found = 10;
    return 10;
  }
  if ((tmp >> 15) & 8191) == val {
    *found = 11;
    return 11;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 511) << (13 - 9)) == val {
    *found = 12;
    return 12;
  }
  tmp = tmp_next;
  if ((tmp >> 9) & 8191) == val {
    *found = 13;
    return 13;
  }
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 7) << (13 - 3)) == val {
    *found = 14;
    return 14;
  }
  tmp = tmp_next;
  if ((tmp >> 3) & 8191) == val {
    *found = 15;
    return 15;
  }
  if ((tmp >> 16) & 8191) == val {
    *found = 16;
    return 16;
  }
  let tmp2 = tmp >> 29;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1023) << (13 - 10)) == val {
    *found = 17;
    return 17;
  }
  tmp = tmp_next;
  if ((tmp >> 10) & 8191) == val {
    *found = 18;
    return 18;
  }
  let tmp2 = tmp >> 23;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (13 - 4)) == val {
    *found = 19;
    return 19;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 8191) == val {
    *found = 20;
    return 20;
  }
  if ((tmp >> 17) & 8191) == val {
    *found = 21;
    return 21;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 2047) << (13 - 11)) == val {
    *found = 22;
    return 22;
  }
  tmp = tmp_next;
  if ((tmp >> 11) & 8191) == val {
    *found = 23;
    return 23;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 31) << (13 - 5)) == val {
    *found = 24;
    return 24;
  }
  tmp = tmp_next;
  if ((tmp >> 5) & 8191) == val {
    *found = 25;
    return 25;
  }
  if ((tmp >> 18) & 8191) == val {
    *found = 26;
    return 26;
  }
  let tmp2 = tmp >> 31;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (13 - 12)) == val {
    *found = 27;
    return 27;
  }
  tmp = tmp_next;
  if ((tmp >> 12) & 8191) == val {
    *found = 28;
    return 28;
  }
  let tmp2 = tmp >> 25;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (13 - 6)) == val {
    *found = 29;
    return 29;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 8191) == val {
    *found = 30;
    return 30;
  }
  if ((tmp >> 19) & 8191) == val {
    *found = 31;
    return 31;
  }
  return offset as u32;
}
pub fn linsearch13_16(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 8191) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 13) & 8191) == val {
    *found = 1;
    return 1;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 127) << (13 - 7)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  if ((tmp >> 7) & 8191) == val {
    *found = 3;
    return 3;
  }
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1) << (13 - 1)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  if ((tmp >> 1) & 8191) == val {
    *found = 5;
    return 5;
  }
  if ((tmp >> 14) & 8191) == val {
    *found = 6;
    return 6;
  }
  let tmp2 = tmp >> 27;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (13 - 8)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 8191) == val {
    *found = 8;
    return 8;
  }
  let tmp2 = tmp >> 21;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (13 - 2)) == val {
    *found = 9;
    return 9;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 8191) == val {
    *found = 10;
    return 10;
  }
  if ((tmp >> 15) & 8191) == val {
    *found = 11;
    return 11;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 511) << (13 - 9)) == val {
    *found = 12;
    return 12;
  }
  tmp = tmp_next;
  if ((tmp >> 9) & 8191) == val {
    *found = 13;
    return 13;
  }
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 7) << (13 - 3)) == val {
    *found = 14;
    return 14;
  }
  tmp = tmp_next;
  if ((tmp >> 3) & 8191) == val {
    *found = 15;
    return 15;
  }
  return (offset - 2) as u32;
}
pub fn linsearch13_8(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 8191) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 13) & 8191) == val {
    *found = 1;
    return 1;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 127) << (13 - 7)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  if ((tmp >> 7) & 8191) == val {
    *found = 3;
    return 3;
  }
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1) << (13 - 1)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  if ((tmp >> 1) & 8191) == val {
    *found = 5;
    return 5;
  }
  if ((tmp >> 14) & 8191) == val {
    *found = 6;
    return 6;
  }
  let tmp2 = tmp >> 27;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (13 - 8)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  return (offset - 3) as u32;
}
pub fn linsearch14_32(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 16383) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 14) & 16383) == val {
    *found = 1;
    return 1;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1023) << (14 - 10)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  if ((tmp >> 10) & 16383) == val {
    *found = 3;
    return 3;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (14 - 6)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 16383) == val {
    *found = 5;
    return 5;
  }
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (14 - 2)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 16383) == val {
    *found = 7;
    return 7;
  }
  if ((tmp >> 16) & 16383) == val {
    *found = 8;
    return 8;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (14 - 12)) == val {
    *found = 9;
    return 9;
  }
  tmp = tmp_next;
  if ((tmp >> 12) & 16383) == val {
    *found = 10;
    return 10;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (14 - 8)) == val {
    *found = 11;
    return 11;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 16383) == val {
    *found = 12;
    return 12;
  }
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (14 - 4)) == val {
    *found = 13;
    return 13;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 16383) == val {
    *found = 14;
    return 14;
  }
  if ((tmp >> 18) & 16383) == val {
    *found = 15;
    return 15;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 16383) == val {
    *found = 16;
    return 16;
  }
  if ((tmp >> 14) & 16383) == val {
    *found = 17;
    return 17;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1023) << (14 - 10)) == val {
    *found = 18;
    return 18;
  }
  tmp = tmp_next;
  if ((tmp >> 10) & 16383) == val {
    *found = 19;
    return 19;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (14 - 6)) == val {
    *found = 20;
    return 20;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 16383) == val {
    *found = 21;
    return 21;
  }
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (14 - 2)) == val {
    *found = 22;
    return 22;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 16383) == val {
    *found = 23;
    return 23;
  }
  if ((tmp >> 16) & 16383) == val {
    *found = 24;
    return 24;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (14 - 12)) == val {
    *found = 25;
    return 25;
  }
  tmp = tmp_next;
  if ((tmp >> 12) & 16383) == val {
    *found = 26;
    return 26;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (14 - 8)) == val {
    *found = 27;
    return 27;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 16383) == val {
    *found = 28;
    return 28;
  }
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (14 - 4)) == val {
    *found = 29;
    return 29;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 16383) == val {
    *found = 30;
    return 30;
  }
  if ((tmp >> 18) & 16383) == val {
    *found = 31;
    return 31;
  }
  return offset as u32;
}
pub fn linsearch14_16(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 16383) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 14) & 16383) == val {
    *found = 1;
    return 1;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1023) << (14 - 10)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  if ((tmp >> 10) & 16383) == val {
    *found = 3;
    return 3;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (14 - 6)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 16383) == val {
    *found = 5;
    return 5;
  }
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (14 - 2)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 16383) == val {
    *found = 7;
    return 7;
  }
  if ((tmp >> 16) & 16383) == val {
    *found = 8;
    return 8;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (14 - 12)) == val {
    *found = 9;
    return 9;
  }
  tmp = tmp_next;
  if ((tmp >> 12) & 16383) == val {
    *found = 10;
    return 10;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (14 - 8)) == val {
    *found = 11;
    return 11;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 16383) == val {
    *found = 12;
    return 12;
  }
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (14 - 4)) == val {
    *found = 13;
    return 13;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 16383) == val {
    *found = 14;
    return 14;
  }
  if ((tmp >> 18) & 16383) == val {
    *found = 15;
    return 15;
  }
  return offset as u32;
}
pub fn linsearch14_8(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 16383) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 14) & 16383) == val {
    *found = 1;
    return 1;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1023) << (14 - 10)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  if ((tmp >> 10) & 16383) == val {
    *found = 3;
    return 3;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (14 - 6)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 16383) == val {
    *found = 5;
    return 5;
  }
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (14 - 2)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 16383) == val {
    *found = 7;
    return 7;
  }
  return (offset - 2) as u32;
}
pub fn linsearch15_32(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 32767) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 15) & 32767) == val {
    *found = 1;
    return 1;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 8191) << (15 - 13)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  if ((tmp >> 13) & 32767) == val {
    *found = 3;
    return 3;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 2047) << (15 - 11)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  if ((tmp >> 11) & 32767) == val {
    *found = 5;
    return 5;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 511) << (15 - 9)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  if ((tmp >> 9) & 32767) == val {
    *found = 7;
    return 7;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 127) << (15 - 7)) == val {
    *found = 8;
    return 8;
  }
  tmp = tmp_next;
  if ((tmp >> 7) & 32767) == val {
    *found = 9;
    return 9;
  }
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 31) << (15 - 5)) == val {
    *found = 10;
    return 10;
  }
  tmp = tmp_next;
  if ((tmp >> 5) & 32767) == val {
    *found = 11;
    return 11;
  }
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 7) << (15 - 3)) == val {
    *found = 12;
    return 12;
  }
  tmp = tmp_next;
  if ((tmp >> 3) & 32767) == val {
    *found = 13;
    return 13;
  }
  let tmp2 = tmp >> 18;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1) << (15 - 1)) == val {
    *found = 14;
    return 14;
  }
  tmp = tmp_next;
  if ((tmp >> 1) & 32767) == val {
    *found = 15;
    return 15;
  }
  if ((tmp >> 16) & 32767) == val {
    *found = 16;
    return 16;
  }
  let tmp2 = tmp >> 31;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16383) << (15 - 14)) == val {
    *found = 17;
    return 17;
  }
  tmp = tmp_next;
  if ((tmp >> 14) & 32767) == val {
    *found = 18;
    return 18;
  }
  let tmp2 = tmp >> 29;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (15 - 12)) == val {
    *found = 19;
    return 19;
  }
  tmp = tmp_next;
  if ((tmp >> 12) & 32767) == val {
    *found = 20;
    return 20;
  }
  let tmp2 = tmp >> 27;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1023) << (15 - 10)) == val {
    *found = 21;
    return 21;
  }
  tmp = tmp_next;
  if ((tmp >> 10) & 32767) == val {
    *found = 22;
    return 22;
  }
  let tmp2 = tmp >> 25;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (15 - 8)) == val {
    *found = 23;
    return 23;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 32767) == val {
    *found = 24;
    return 24;
  }
  let tmp2 = tmp >> 23;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (15 - 6)) == val {
    *found = 25;
    return 25;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 32767) == val {
    *found = 26;
    return 26;
  }
  let tmp2 = tmp >> 21;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (15 - 4)) == val {
    *found = 27;
    return 27;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 32767) == val {
    *found = 28;
    return 28;
  }
  let tmp2 = tmp >> 19;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (15 - 2)) == val {
    *found = 29;
    return 29;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 32767) == val {
    *found = 30;
    return 30;
  }
  if ((tmp >> 17) & 32767) == val {
    *found = 31;
    return 31;
  }
  return offset as u32;
}
pub fn linsearch15_16(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 32767) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 15) & 32767) == val {
    *found = 1;
    return 1;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 8191) << (15 - 13)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  if ((tmp >> 13) & 32767) == val {
    *found = 3;
    return 3;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 2047) << (15 - 11)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  if ((tmp >> 11) & 32767) == val {
    *found = 5;
    return 5;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 511) << (15 - 9)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  if ((tmp >> 9) & 32767) == val {
    *found = 7;
    return 7;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 127) << (15 - 7)) == val {
    *found = 8;
    return 8;
  }
  tmp = tmp_next;
  if ((tmp >> 7) & 32767) == val {
    *found = 9;
    return 9;
  }
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 31) << (15 - 5)) == val {
    *found = 10;
    return 10;
  }
  tmp = tmp_next;
  if ((tmp >> 5) & 32767) == val {
    *found = 11;
    return 11;
  }
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 7) << (15 - 3)) == val {
    *found = 12;
    return 12;
  }
  tmp = tmp_next;
  if ((tmp >> 3) & 32767) == val {
    *found = 13;
    return 13;
  }
  let tmp2 = tmp >> 18;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1) << (15 - 1)) == val {
    *found = 14;
    return 14;
  }
  tmp = tmp_next;
  if ((tmp >> 1) & 32767) == val {
    *found = 15;
    return 15;
  }
  return (offset - 2) as u32;
}
pub fn linsearch15_8(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 32767) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 15) & 32767) == val {
    *found = 1;
    return 1;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 8191) << (15 - 13)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  if ((tmp >> 13) & 32767) == val {
    *found = 3;
    return 3;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 2047) << (15 - 11)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  if ((tmp >> 11) & 32767) == val {
    *found = 5;
    return 5;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 511) << (15 - 9)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  if ((tmp >> 9) & 32767) == val {
    *found = 7;
    return 7;
  }
  return (offset - 1) as u32;
}
pub fn linsearch16_32(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 65535) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 16) & 65535) == val {
    *found = 1;
    return 1;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 65535) == val {
    *found = 2;
    return 2;
  }
  if ((tmp >> 16) & 65535) == val {
    *found = 3;
    return 3;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 65535) == val {
    *found = 4;
    return 4;
  }
  if ((tmp >> 16) & 65535) == val {
    *found = 5;
    return 5;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 65535) == val {
    *found = 6;
    return 6;
  }
  if ((tmp >> 16) & 65535) == val {
    *found = 7;
    return 7;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 65535) == val {
    *found = 8;
    return 8;
  }
  if ((tmp >> 16) & 65535) == val {
    *found = 9;
    return 9;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 65535) == val {
    *found = 10;
    return 10;
  }
  if ((tmp >> 16) & 65535) == val {
    *found = 11;
    return 11;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 65535) == val {
    *found = 12;
    return 12;
  }
  if ((tmp >> 16) & 65535) == val {
    *found = 13;
    return 13;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 65535) == val {
    *found = 14;
    return 14;
  }
  if ((tmp >> 16) & 65535) == val {
    *found = 15;
    return 15;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 65535) == val {
    *found = 16;
    return 16;
  }
  if ((tmp >> 16) & 65535) == val {
    *found = 17;
    return 17;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 65535) == val {
    *found = 18;
    return 18;
  }
  if ((tmp >> 16) & 65535) == val {
    *found = 19;
    return 19;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 65535) == val {
    *found = 20;
    return 20;
  }
  if ((tmp >> 16) & 65535) == val {
    *found = 21;
    return 21;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 65535) == val {
    *found = 22;
    return 22;
  }
  if ((tmp >> 16) & 65535) == val {
    *found = 23;
    return 23;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 65535) == val {
    *found = 24;
    return 24;
  }
  if ((tmp >> 16) & 65535) == val {
    *found = 25;
    return 25;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 65535) == val {
    *found = 26;
    return 26;
  }
  if ((tmp >> 16) & 65535) == val {
    *found = 27;
    return 27;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 65535) == val {
    *found = 28;
    return 28;
  }
  if ((tmp >> 16) & 65535) == val {
    *found = 29;
    return 29;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 65535) == val {
    *found = 30;
    return 30;
  }
  if ((tmp >> 16) & 65535) == val {
    *found = 31;
    return 31;
  }
  return offset as u32;
}
pub fn linsearch16_16(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 65535) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 16) & 65535) == val {
    *found = 1;
    return 1;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 65535) == val {
    *found = 2;
    return 2;
  }
  if ((tmp >> 16) & 65535) == val {
    *found = 3;
    return 3;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 65535) == val {
    *found = 4;
    return 4;
  }
  if ((tmp >> 16) & 65535) == val {
    *found = 5;
    return 5;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 65535) == val {
    *found = 6;
    return 6;
  }
  if ((tmp >> 16) & 65535) == val {
    *found = 7;
    return 7;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 65535) == val {
    *found = 8;
    return 8;
  }
  if ((tmp >> 16) & 65535) == val {
    *found = 9;
    return 9;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 65535) == val {
    *found = 10;
    return 10;
  }
  if ((tmp >> 16) & 65535) == val {
    *found = 11;
    return 11;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 65535) == val {
    *found = 12;
    return 12;
  }
  if ((tmp >> 16) & 65535) == val {
    *found = 13;
    return 13;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 65535) == val {
    *found = 14;
    return 14;
  }
  if ((tmp >> 16) & 65535) == val {
    *found = 15;
    return 15;
  }
  return offset as u32;
}
pub fn linsearch16_8(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 65535) == val {
    *found = 0;
    return 0;
  }
  if ((tmp >> 16) & 65535) == val {
    *found = 1;
    return 1;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 65535) == val {
    *found = 2;
    return 2;
  }
  if ((tmp >> 16) & 65535) == val {
    *found = 3;
    return 3;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 65535) == val {
    *found = 4;
    return 4;
  }
  if ((tmp >> 16) & 65535) == val {
    *found = 5;
    return 5;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 65535) == val {
    *found = 6;
    return 6;
  }
  if ((tmp >> 16) & 65535) == val {
    *found = 7;
    return 7;
  }
  return offset as u32;
}
pub fn linsearch17_32(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 131071) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 17;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (17 - 2)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 131071) == val {
    *found = 2;
    return 2;
  }
  let tmp2 = tmp >> 19;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (17 - 4)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 131071) == val {
    *found = 4;
    return 4;
  }
  let tmp2 = tmp >> 21;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (17 - 6)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 131071) == val {
    *found = 6;
    return 6;
  }
  let tmp2 = tmp >> 23;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (17 - 8)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 131071) == val {
    *found = 8;
    return 8;
  }
  let tmp2 = tmp >> 25;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1023) << (17 - 10)) == val {
    *found = 9;
    return 9;
  }
  tmp = tmp_next;
  if ((tmp >> 10) & 131071) == val {
    *found = 10;
    return 10;
  }
  let tmp2 = tmp >> 27;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (17 - 12)) == val {
    *found = 11;
    return 11;
  }
  tmp = tmp_next;
  if ((tmp >> 12) & 131071) == val {
    *found = 12;
    return 12;
  }
  let tmp2 = tmp >> 29;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16383) << (17 - 14)) == val {
    *found = 13;
    return 13;
  }
  tmp = tmp_next;
  if ((tmp >> 14) & 131071) == val {
    *found = 14;
    return 14;
  }
  let tmp2 = tmp >> 31;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (17 - 16)) == val {
    *found = 15;
    return 15;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1) << (17 - 1)) == val {
    *found = 16;
    return 16;
  }
  tmp = tmp_next;
  if ((tmp >> 1) & 131071) == val {
    *found = 17;
    return 17;
  }
  let tmp2 = tmp >> 18;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 7) << (17 - 3)) == val {
    *found = 18;
    return 18;
  }
  tmp = tmp_next;
  if ((tmp >> 3) & 131071) == val {
    *found = 19;
    return 19;
  }
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 31) << (17 - 5)) == val {
    *found = 20;
    return 20;
  }
  tmp = tmp_next;
  if ((tmp >> 5) & 131071) == val {
    *found = 21;
    return 21;
  }
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 127) << (17 - 7)) == val {
    *found = 22;
    return 22;
  }
  tmp = tmp_next;
  if ((tmp >> 7) & 131071) == val {
    *found = 23;
    return 23;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 511) << (17 - 9)) == val {
    *found = 24;
    return 24;
  }
  tmp = tmp_next;
  if ((tmp >> 9) & 131071) == val {
    *found = 25;
    return 25;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 2047) << (17 - 11)) == val {
    *found = 26;
    return 26;
  }
  tmp = tmp_next;
  if ((tmp >> 11) & 131071) == val {
    *found = 27;
    return 27;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 8191) << (17 - 13)) == val {
    *found = 28;
    return 28;
  }
  tmp = tmp_next;
  if ((tmp >> 13) & 131071) == val {
    *found = 29;
    return 29;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 32767) << (17 - 15)) == val {
    *found = 30;
    return 30;
  }
  tmp = tmp_next;
  if ((tmp >> 15) & 131071) == val {
    *found = 31;
    return 31;
  }
  return offset as u32;
}
pub fn linsearch17_16(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 131071) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 17;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (17 - 2)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 131071) == val {
    *found = 2;
    return 2;
  }
  let tmp2 = tmp >> 19;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (17 - 4)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 131071) == val {
    *found = 4;
    return 4;
  }
  let tmp2 = tmp >> 21;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (17 - 6)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 131071) == val {
    *found = 6;
    return 6;
  }
  let tmp2 = tmp >> 23;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (17 - 8)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 131071) == val {
    *found = 8;
    return 8;
  }
  let tmp2 = tmp >> 25;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1023) << (17 - 10)) == val {
    *found = 9;
    return 9;
  }
  tmp = tmp_next;
  if ((tmp >> 10) & 131071) == val {
    *found = 10;
    return 10;
  }
  let tmp2 = tmp >> 27;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (17 - 12)) == val {
    *found = 11;
    return 11;
  }
  tmp = tmp_next;
  if ((tmp >> 12) & 131071) == val {
    *found = 12;
    return 12;
  }
  let tmp2 = tmp >> 29;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16383) << (17 - 14)) == val {
    *found = 13;
    return 13;
  }
  tmp = tmp_next;
  if ((tmp >> 14) & 131071) == val {
    *found = 14;
    return 14;
  }
  let tmp2 = tmp >> 31;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (17 - 16)) == val {
    *found = 15;
    return 15;
  }
  tmp = tmp_next;
  return (offset - 2) as u32;
}
pub fn linsearch17_8(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 131071) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 17;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (17 - 2)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 131071) == val {
    *found = 2;
    return 2;
  }
  let tmp2 = tmp >> 19;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (17 - 4)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 131071) == val {
    *found = 4;
    return 4;
  }
  let tmp2 = tmp >> 21;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (17 - 6)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 131071) == val {
    *found = 6;
    return 6;
  }
  let tmp2 = tmp >> 23;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (17 - 8)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  return (offset - 3) as u32;
}
pub fn linsearch18_32(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 262143) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 18;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (18 - 4)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 262143) == val {
    *found = 2;
    return 2;
  }
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (18 - 8)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 262143) == val {
    *found = 4;
    return 4;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (18 - 12)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  if ((tmp >> 12) & 262143) == val {
    *found = 6;
    return 6;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (18 - 16)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (18 - 2)) == val {
    *found = 8;
    return 8;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 262143) == val {
    *found = 9;
    return 9;
  }
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (18 - 6)) == val {
    *found = 10;
    return 10;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 262143) == val {
    *found = 11;
    return 11;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1023) << (18 - 10)) == val {
    *found = 12;
    return 12;
  }
  tmp = tmp_next;
  if ((tmp >> 10) & 262143) == val {
    *found = 13;
    return 13;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16383) << (18 - 14)) == val {
    *found = 14;
    return 14;
  }
  tmp = tmp_next;
  if ((tmp >> 14) & 262143) == val {
    *found = 15;
    return 15;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 262143) == val {
    *found = 16;
    return 16;
  }
  let tmp2 = tmp >> 18;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (18 - 4)) == val {
    *found = 17;
    return 17;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 262143) == val {
    *found = 18;
    return 18;
  }
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (18 - 8)) == val {
    *found = 19;
    return 19;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 262143) == val {
    *found = 20;
    return 20;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (18 - 12)) == val {
    *found = 21;
    return 21;
  }
  tmp = tmp_next;
  if ((tmp >> 12) & 262143) == val {
    *found = 22;
    return 22;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (18 - 16)) == val {
    *found = 23;
    return 23;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (18 - 2)) == val {
    *found = 24;
    return 24;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 262143) == val {
    *found = 25;
    return 25;
  }
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (18 - 6)) == val {
    *found = 26;
    return 26;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 262143) == val {
    *found = 27;
    return 27;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1023) << (18 - 10)) == val {
    *found = 28;
    return 28;
  }
  tmp = tmp_next;
  if ((tmp >> 10) & 262143) == val {
    *found = 29;
    return 29;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16383) << (18 - 14)) == val {
    *found = 30;
    return 30;
  }
  tmp = tmp_next;
  if ((tmp >> 14) & 262143) == val {
    *found = 31;
    return 31;
  }
  return offset as u32;
}
pub fn linsearch18_16(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 262143) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 18;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (18 - 4)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 262143) == val {
    *found = 2;
    return 2;
  }
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (18 - 8)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 262143) == val {
    *found = 4;
    return 4;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (18 - 12)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  if ((tmp >> 12) & 262143) == val {
    *found = 6;
    return 6;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (18 - 16)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (18 - 2)) == val {
    *found = 8;
    return 8;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 262143) == val {
    *found = 9;
    return 9;
  }
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (18 - 6)) == val {
    *found = 10;
    return 10;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 262143) == val {
    *found = 11;
    return 11;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1023) << (18 - 10)) == val {
    *found = 12;
    return 12;
  }
  tmp = tmp_next;
  if ((tmp >> 10) & 262143) == val {
    *found = 13;
    return 13;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16383) << (18 - 14)) == val {
    *found = 14;
    return 14;
  }
  tmp = tmp_next;
  if ((tmp >> 14) & 262143) == val {
    *found = 15;
    return 15;
  }
  return offset as u32;
}
pub fn linsearch18_8(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 262143) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 18;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (18 - 4)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 262143) == val {
    *found = 2;
    return 2;
  }
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (18 - 8)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 262143) == val {
    *found = 4;
    return 4;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (18 - 12)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  if ((tmp >> 12) & 262143) == val {
    *found = 6;
    return 6;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (18 - 16)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  return (offset - 2) as u32;
}
pub fn linsearch19_32(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 524287) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 19;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (19 - 6)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 524287) == val {
    *found = 2;
    return 2;
  }
  let tmp2 = tmp >> 25;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (19 - 12)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  if ((tmp >> 12) & 524287) == val {
    *found = 4;
    return 4;
  }
  let tmp2 = tmp >> 31;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 262143) << (19 - 18)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 18;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 31) << (19 - 5)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  if ((tmp >> 5) & 524287) == val {
    *found = 7;
    return 7;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 2047) << (19 - 11)) == val {
    *found = 8;
    return 8;
  }
  tmp = tmp_next;
  if ((tmp >> 11) & 524287) == val {
    *found = 9;
    return 9;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 131071) << (19 - 17)) == val {
    *found = 10;
    return 10;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 17;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (19 - 4)) == val {
    *found = 11;
    return 11;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 524287) == val {
    *found = 12;
    return 12;
  }
  let tmp2 = tmp >> 23;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1023) << (19 - 10)) == val {
    *found = 13;
    return 13;
  }
  tmp = tmp_next;
  if ((tmp >> 10) & 524287) == val {
    *found = 14;
    return 14;
  }
  let tmp2 = tmp >> 29;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (19 - 16)) == val {
    *found = 15;
    return 15;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 7) << (19 - 3)) == val {
    *found = 16;
    return 16;
  }
  tmp = tmp_next;
  if ((tmp >> 3) & 524287) == val {
    *found = 17;
    return 17;
  }
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 511) << (19 - 9)) == val {
    *found = 18;
    return 18;
  }
  tmp = tmp_next;
  if ((tmp >> 9) & 524287) == val {
    *found = 19;
    return 19;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 32767) << (19 - 15)) == val {
    *found = 20;
    return 20;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 15;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (19 - 2)) == val {
    *found = 21;
    return 21;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 524287) == val {
    *found = 22;
    return 22;
  }
  let tmp2 = tmp >> 21;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (19 - 8)) == val {
    *found = 23;
    return 23;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 524287) == val {
    *found = 24;
    return 24;
  }
  let tmp2 = tmp >> 27;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16383) << (19 - 14)) == val {
    *found = 25;
    return 25;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 14;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1) << (19 - 1)) == val {
    *found = 26;
    return 26;
  }
  tmp = tmp_next;
  if ((tmp >> 1) & 524287) == val {
    *found = 27;
    return 27;
  }
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 127) << (19 - 7)) == val {
    *found = 28;
    return 28;
  }
  tmp = tmp_next;
  if ((tmp >> 7) & 524287) == val {
    *found = 29;
    return 29;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 8191) << (19 - 13)) == val {
    *found = 30;
    return 30;
  }
  tmp = tmp_next;
  if ((tmp >> 13) & 524287) == val {
    *found = 31;
    return 31;
  }
  return offset as u32;
}
pub fn linsearch19_16(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 524287) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 19;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (19 - 6)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 524287) == val {
    *found = 2;
    return 2;
  }
  let tmp2 = tmp >> 25;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (19 - 12)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  if ((tmp >> 12) & 524287) == val {
    *found = 4;
    return 4;
  }
  let tmp2 = tmp >> 31;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 262143) << (19 - 18)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 18;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 31) << (19 - 5)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  if ((tmp >> 5) & 524287) == val {
    *found = 7;
    return 7;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 2047) << (19 - 11)) == val {
    *found = 8;
    return 8;
  }
  tmp = tmp_next;
  if ((tmp >> 11) & 524287) == val {
    *found = 9;
    return 9;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 131071) << (19 - 17)) == val {
    *found = 10;
    return 10;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 17;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (19 - 4)) == val {
    *found = 11;
    return 11;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 524287) == val {
    *found = 12;
    return 12;
  }
  let tmp2 = tmp >> 23;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1023) << (19 - 10)) == val {
    *found = 13;
    return 13;
  }
  tmp = tmp_next;
  if ((tmp >> 10) & 524287) == val {
    *found = 14;
    return 14;
  }
  let tmp2 = tmp >> 29;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (19 - 16)) == val {
    *found = 15;
    return 15;
  }
  tmp = tmp_next;
  return (offset - 2) as u32;
}
pub fn linsearch19_8(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 524287) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 19;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (19 - 6)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 524287) == val {
    *found = 2;
    return 2;
  }
  let tmp2 = tmp >> 25;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (19 - 12)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  if ((tmp >> 12) & 524287) == val {
    *found = 4;
    return 4;
  }
  let tmp2 = tmp >> 31;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 262143) << (19 - 18)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 18;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 31) << (19 - 5)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  if ((tmp >> 5) & 524287) == val {
    *found = 7;
    return 7;
  }
  return (offset - 1) as u32;
}
pub fn linsearch20_32(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 1048575) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (20 - 8)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 1048575) == val {
    *found = 2;
    return 2;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (20 - 16)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (20 - 4)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 1048575) == val {
    *found = 5;
    return 5;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (20 - 12)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  if ((tmp >> 12) & 1048575) == val {
    *found = 7;
    return 7;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 1048575) == val {
    *found = 8;
    return 8;
  }
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (20 - 8)) == val {
    *found = 9;
    return 9;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 1048575) == val {
    *found = 10;
    return 10;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (20 - 16)) == val {
    *found = 11;
    return 11;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (20 - 4)) == val {
    *found = 12;
    return 12;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 1048575) == val {
    *found = 13;
    return 13;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (20 - 12)) == val {
    *found = 14;
    return 14;
  }
  tmp = tmp_next;
  if ((tmp >> 12) & 1048575) == val {
    *found = 15;
    return 15;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 1048575) == val {
    *found = 16;
    return 16;
  }
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (20 - 8)) == val {
    *found = 17;
    return 17;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 1048575) == val {
    *found = 18;
    return 18;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (20 - 16)) == val {
    *found = 19;
    return 19;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (20 - 4)) == val {
    *found = 20;
    return 20;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 1048575) == val {
    *found = 21;
    return 21;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (20 - 12)) == val {
    *found = 22;
    return 22;
  }
  tmp = tmp_next;
  if ((tmp >> 12) & 1048575) == val {
    *found = 23;
    return 23;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 1048575) == val {
    *found = 24;
    return 24;
  }
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (20 - 8)) == val {
    *found = 25;
    return 25;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 1048575) == val {
    *found = 26;
    return 26;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (20 - 16)) == val {
    *found = 27;
    return 27;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (20 - 4)) == val {
    *found = 28;
    return 28;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 1048575) == val {
    *found = 29;
    return 29;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (20 - 12)) == val {
    *found = 30;
    return 30;
  }
  tmp = tmp_next;
  if ((tmp >> 12) & 1048575) == val {
    *found = 31;
    return 31;
  }
  return offset as u32;
}
pub fn linsearch20_16(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 1048575) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (20 - 8)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 1048575) == val {
    *found = 2;
    return 2;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (20 - 16)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (20 - 4)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 1048575) == val {
    *found = 5;
    return 5;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (20 - 12)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  if ((tmp >> 12) & 1048575) == val {
    *found = 7;
    return 7;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 1048575) == val {
    *found = 8;
    return 8;
  }
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (20 - 8)) == val {
    *found = 9;
    return 9;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 1048575) == val {
    *found = 10;
    return 10;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (20 - 16)) == val {
    *found = 11;
    return 11;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (20 - 4)) == val {
    *found = 12;
    return 12;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 1048575) == val {
    *found = 13;
    return 13;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (20 - 12)) == val {
    *found = 14;
    return 14;
  }
  tmp = tmp_next;
  if ((tmp >> 12) & 1048575) == val {
    *found = 15;
    return 15;
  }
  return offset as u32;
}
pub fn linsearch20_8(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 1048575) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (20 - 8)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 1048575) == val {
    *found = 2;
    return 2;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (20 - 16)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (20 - 4)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 1048575) == val {
    *found = 5;
    return 5;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (20 - 12)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  if ((tmp >> 12) & 1048575) == val {
    *found = 7;
    return 7;
  }
  return offset as u32;
}
pub fn linsearch21_32(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 2097151) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 21;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1023) << (21 - 10)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  if ((tmp >> 10) & 2097151) == val {
    *found = 2;
    return 2;
  }
  let tmp2 = tmp >> 31;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1048575) << (21 - 20)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 511) << (21 - 9)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  if ((tmp >> 9) & 2097151) == val {
    *found = 5;
    return 5;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 524287) << (21 - 19)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 19;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (21 - 8)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 2097151) == val {
    *found = 8;
    return 8;
  }
  let tmp2 = tmp >> 29;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 262143) << (21 - 18)) == val {
    *found = 9;
    return 9;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 18;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 127) << (21 - 7)) == val {
    *found = 10;
    return 10;
  }
  tmp = tmp_next;
  if ((tmp >> 7) & 2097151) == val {
    *found = 11;
    return 11;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 131071) << (21 - 17)) == val {
    *found = 12;
    return 12;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 17;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (21 - 6)) == val {
    *found = 13;
    return 13;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 2097151) == val {
    *found = 14;
    return 14;
  }
  let tmp2 = tmp >> 27;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (21 - 16)) == val {
    *found = 15;
    return 15;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 31) << (21 - 5)) == val {
    *found = 16;
    return 16;
  }
  tmp = tmp_next;
  if ((tmp >> 5) & 2097151) == val {
    *found = 17;
    return 17;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 32767) << (21 - 15)) == val {
    *found = 18;
    return 18;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 15;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (21 - 4)) == val {
    *found = 19;
    return 19;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 2097151) == val {
    *found = 20;
    return 20;
  }
  let tmp2 = tmp >> 25;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16383) << (21 - 14)) == val {
    *found = 21;
    return 21;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 14;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 7) << (21 - 3)) == val {
    *found = 22;
    return 22;
  }
  tmp = tmp_next;
  if ((tmp >> 3) & 2097151) == val {
    *found = 23;
    return 23;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 8191) << (21 - 13)) == val {
    *found = 24;
    return 24;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 13;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (21 - 2)) == val {
    *found = 25;
    return 25;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 2097151) == val {
    *found = 26;
    return 26;
  }
  let tmp2 = tmp >> 23;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (21 - 12)) == val {
    *found = 27;
    return 27;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 12;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1) << (21 - 1)) == val {
    *found = 28;
    return 28;
  }
  tmp = tmp_next;
  if ((tmp >> 1) & 2097151) == val {
    *found = 29;
    return 29;
  }
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 2047) << (21 - 11)) == val {
    *found = 30;
    return 30;
  }
  tmp = tmp_next;
  if ((tmp >> 11) & 2097151) == val {
    *found = 31;
    return 31;
  }
  return offset as u32;
}
pub fn linsearch21_16(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 2097151) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 21;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1023) << (21 - 10)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  if ((tmp >> 10) & 2097151) == val {
    *found = 2;
    return 2;
  }
  let tmp2 = tmp >> 31;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1048575) << (21 - 20)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 511) << (21 - 9)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  if ((tmp >> 9) & 2097151) == val {
    *found = 5;
    return 5;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 524287) << (21 - 19)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 19;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (21 - 8)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 2097151) == val {
    *found = 8;
    return 8;
  }
  let tmp2 = tmp >> 29;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 262143) << (21 - 18)) == val {
    *found = 9;
    return 9;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 18;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 127) << (21 - 7)) == val {
    *found = 10;
    return 10;
  }
  tmp = tmp_next;
  if ((tmp >> 7) & 2097151) == val {
    *found = 11;
    return 11;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 131071) << (21 - 17)) == val {
    *found = 12;
    return 12;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 17;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (21 - 6)) == val {
    *found = 13;
    return 13;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 2097151) == val {
    *found = 14;
    return 14;
  }
  let tmp2 = tmp >> 27;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (21 - 16)) == val {
    *found = 15;
    return 15;
  }
  tmp = tmp_next;
  return (offset - 2) as u32;
}
pub fn linsearch21_8(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 2097151) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 21;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1023) << (21 - 10)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  if ((tmp >> 10) & 2097151) == val {
    *found = 2;
    return 2;
  }
  let tmp2 = tmp >> 31;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1048575) << (21 - 20)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 511) << (21 - 9)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  if ((tmp >> 9) & 2097151) == val {
    *found = 5;
    return 5;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 524287) << (21 - 19)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 19;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (21 - 8)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  return (offset - 3) as u32;
}
pub fn linsearch22_32(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 4194303) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (22 - 12)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 12;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (22 - 2)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 4194303) == val {
    *found = 3;
    return 3;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16383) << (22 - 14)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 14;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (22 - 4)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 4194303) == val {
    *found = 6;
    return 6;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (22 - 16)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (22 - 6)) == val {
    *found = 8;
    return 8;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 4194303) == val {
    *found = 9;
    return 9;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 262143) << (22 - 18)) == val {
    *found = 10;
    return 10;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 18;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (22 - 8)) == val {
    *found = 11;
    return 11;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 4194303) == val {
    *found = 12;
    return 12;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1048575) << (22 - 20)) == val {
    *found = 13;
    return 13;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1023) << (22 - 10)) == val {
    *found = 14;
    return 14;
  }
  tmp = tmp_next;
  if ((tmp >> 10) & 4194303) == val {
    *found = 15;
    return 15;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 4194303) == val {
    *found = 16;
    return 16;
  }
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (22 - 12)) == val {
    *found = 17;
    return 17;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 12;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (22 - 2)) == val {
    *found = 18;
    return 18;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 4194303) == val {
    *found = 19;
    return 19;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16383) << (22 - 14)) == val {
    *found = 20;
    return 20;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 14;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (22 - 4)) == val {
    *found = 21;
    return 21;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 4194303) == val {
    *found = 22;
    return 22;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (22 - 16)) == val {
    *found = 23;
    return 23;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (22 - 6)) == val {
    *found = 24;
    return 24;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 4194303) == val {
    *found = 25;
    return 25;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 262143) << (22 - 18)) == val {
    *found = 26;
    return 26;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 18;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (22 - 8)) == val {
    *found = 27;
    return 27;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 4194303) == val {
    *found = 28;
    return 28;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1048575) << (22 - 20)) == val {
    *found = 29;
    return 29;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1023) << (22 - 10)) == val {
    *found = 30;
    return 30;
  }
  tmp = tmp_next;
  if ((tmp >> 10) & 4194303) == val {
    *found = 31;
    return 31;
  }
  return offset as u32;
}
pub fn linsearch22_16(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 4194303) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (22 - 12)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 12;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (22 - 2)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 4194303) == val {
    *found = 3;
    return 3;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16383) << (22 - 14)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 14;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (22 - 4)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 4194303) == val {
    *found = 6;
    return 6;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (22 - 16)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (22 - 6)) == val {
    *found = 8;
    return 8;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 4194303) == val {
    *found = 9;
    return 9;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 262143) << (22 - 18)) == val {
    *found = 10;
    return 10;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 18;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (22 - 8)) == val {
    *found = 11;
    return 11;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 4194303) == val {
    *found = 12;
    return 12;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1048575) << (22 - 20)) == val {
    *found = 13;
    return 13;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1023) << (22 - 10)) == val {
    *found = 14;
    return 14;
  }
  tmp = tmp_next;
  if ((tmp >> 10) & 4194303) == val {
    *found = 15;
    return 15;
  }
  return offset as u32;
}
pub fn linsearch22_8(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 4194303) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (22 - 12)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 12;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (22 - 2)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 4194303) == val {
    *found = 3;
    return 3;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16383) << (22 - 14)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 14;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (22 - 4)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 4194303) == val {
    *found = 6;
    return 6;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (22 - 16)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  return (offset - 2) as u32;
}
pub fn linsearch23_32(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 8388607) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 23;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16383) << (23 - 14)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 14;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 31) << (23 - 5)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  if ((tmp >> 5) & 8388607) == val {
    *found = 3;
    return 3;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 524287) << (23 - 19)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 19;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1023) << (23 - 10)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 10;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1) << (23 - 1)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  if ((tmp >> 1) & 8388607) == val {
    *found = 7;
    return 7;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 32767) << (23 - 15)) == val {
    *found = 8;
    return 8;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 15;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (23 - 6)) == val {
    *found = 9;
    return 9;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 8388607) == val {
    *found = 10;
    return 10;
  }
  let tmp2 = tmp >> 29;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1048575) << (23 - 20)) == val {
    *found = 11;
    return 11;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 2047) << (23 - 11)) == val {
    *found = 12;
    return 12;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 11;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (23 - 2)) == val {
    *found = 13;
    return 13;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 8388607) == val {
    *found = 14;
    return 14;
  }
  let tmp2 = tmp >> 25;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (23 - 16)) == val {
    *found = 15;
    return 15;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 127) << (23 - 7)) == val {
    *found = 16;
    return 16;
  }
  tmp = tmp_next;
  if ((tmp >> 7) & 8388607) == val {
    *found = 17;
    return 17;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 2097151) << (23 - 21)) == val {
    *found = 18;
    return 18;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 21;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (23 - 12)) == val {
    *found = 19;
    return 19;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 12;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 7) << (23 - 3)) == val {
    *found = 20;
    return 20;
  }
  tmp = tmp_next;
  if ((tmp >> 3) & 8388607) == val {
    *found = 21;
    return 21;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 131071) << (23 - 17)) == val {
    *found = 22;
    return 22;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 17;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (23 - 8)) == val {
    *found = 23;
    return 23;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 8388607) == val {
    *found = 24;
    return 24;
  }
  let tmp2 = tmp >> 31;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4194303) << (23 - 22)) == val {
    *found = 25;
    return 25;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 8191) << (23 - 13)) == val {
    *found = 26;
    return 26;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 13;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (23 - 4)) == val {
    *found = 27;
    return 27;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 8388607) == val {
    *found = 28;
    return 28;
  }
  let tmp2 = tmp >> 27;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 262143) << (23 - 18)) == val {
    *found = 29;
    return 29;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 18;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 511) << (23 - 9)) == val {
    *found = 30;
    return 30;
  }
  tmp = tmp_next;
  if ((tmp >> 9) & 8388607) == val {
    *found = 31;
    return 31;
  }
  return offset as u32;
}
pub fn linsearch23_16(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 8388607) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 23;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16383) << (23 - 14)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 14;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 31) << (23 - 5)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  if ((tmp >> 5) & 8388607) == val {
    *found = 3;
    return 3;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 524287) << (23 - 19)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 19;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1023) << (23 - 10)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 10;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1) << (23 - 1)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  if ((tmp >> 1) & 8388607) == val {
    *found = 7;
    return 7;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 32767) << (23 - 15)) == val {
    *found = 8;
    return 8;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 15;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (23 - 6)) == val {
    *found = 9;
    return 9;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 8388607) == val {
    *found = 10;
    return 10;
  }
  let tmp2 = tmp >> 29;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1048575) << (23 - 20)) == val {
    *found = 11;
    return 11;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 2047) << (23 - 11)) == val {
    *found = 12;
    return 12;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 11;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (23 - 2)) == val {
    *found = 13;
    return 13;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 8388607) == val {
    *found = 14;
    return 14;
  }
  let tmp2 = tmp >> 25;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (23 - 16)) == val {
    *found = 15;
    return 15;
  }
  tmp = tmp_next;
  return (offset - 2) as u32;
}
pub fn linsearch23_8(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 8388607) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 23;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16383) << (23 - 14)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 14;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 31) << (23 - 5)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  if ((tmp >> 5) & 8388607) == val {
    *found = 3;
    return 3;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 524287) << (23 - 19)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 19;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1023) << (23 - 10)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 10;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1) << (23 - 1)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  if ((tmp >> 1) & 8388607) == val {
    *found = 7;
    return 7;
  }
  return (offset - 1) as u32;
}
pub fn linsearch24_32(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 16777215) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (24 - 16)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (24 - 8)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 16777215) == val {
    *found = 3;
    return 3;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 16777215) == val {
    *found = 4;
    return 4;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (24 - 16)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (24 - 8)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 16777215) == val {
    *found = 7;
    return 7;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 16777215) == val {
    *found = 8;
    return 8;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (24 - 16)) == val {
    *found = 9;
    return 9;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (24 - 8)) == val {
    *found = 10;
    return 10;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 16777215) == val {
    *found = 11;
    return 11;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 16777215) == val {
    *found = 12;
    return 12;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (24 - 16)) == val {
    *found = 13;
    return 13;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (24 - 8)) == val {
    *found = 14;
    return 14;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 16777215) == val {
    *found = 15;
    return 15;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 16777215) == val {
    *found = 16;
    return 16;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (24 - 16)) == val {
    *found = 17;
    return 17;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (24 - 8)) == val {
    *found = 18;
    return 18;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 16777215) == val {
    *found = 19;
    return 19;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 16777215) == val {
    *found = 20;
    return 20;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (24 - 16)) == val {
    *found = 21;
    return 21;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (24 - 8)) == val {
    *found = 22;
    return 22;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 16777215) == val {
    *found = 23;
    return 23;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 16777215) == val {
    *found = 24;
    return 24;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (24 - 16)) == val {
    *found = 25;
    return 25;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (24 - 8)) == val {
    *found = 26;
    return 26;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 16777215) == val {
    *found = 27;
    return 27;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 16777215) == val {
    *found = 28;
    return 28;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (24 - 16)) == val {
    *found = 29;
    return 29;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (24 - 8)) == val {
    *found = 30;
    return 30;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 16777215) == val {
    *found = 31;
    return 31;
  }
  return offset as u32;
}
pub fn linsearch24_16(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 16777215) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (24 - 16)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (24 - 8)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 16777215) == val {
    *found = 3;
    return 3;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 16777215) == val {
    *found = 4;
    return 4;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (24 - 16)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (24 - 8)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 16777215) == val {
    *found = 7;
    return 7;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 16777215) == val {
    *found = 8;
    return 8;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (24 - 16)) == val {
    *found = 9;
    return 9;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (24 - 8)) == val {
    *found = 10;
    return 10;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 16777215) == val {
    *found = 11;
    return 11;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 16777215) == val {
    *found = 12;
    return 12;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (24 - 16)) == val {
    *found = 13;
    return 13;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (24 - 8)) == val {
    *found = 14;
    return 14;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 16777215) == val {
    *found = 15;
    return 15;
  }
  return offset as u32;
}
pub fn linsearch24_8(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 16777215) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (24 - 16)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (24 - 8)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 16777215) == val {
    *found = 3;
    return 3;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 16777215) == val {
    *found = 4;
    return 4;
  }
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (24 - 16)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (24 - 8)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  if ((tmp >> 8) & 16777215) == val {
    *found = 7;
    return 7;
  }
  return offset as u32;
}
pub fn linsearch25_32(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 33554431) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 25;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 262143) << (25 - 18)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 18;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 2047) << (25 - 11)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 11;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (25 - 4)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 33554431) == val {
    *found = 4;
    return 4;
  }
  let tmp2 = tmp >> 29;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4194303) << (25 - 22)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 32767) << (25 - 15)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 15;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (25 - 8)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 8;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1) << (25 - 1)) == val {
    *found = 8;
    return 8;
  }
  tmp = tmp_next;
  if ((tmp >> 1) & 33554431) == val {
    *found = 9;
    return 9;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 524287) << (25 - 19)) == val {
    *found = 10;
    return 10;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 19;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (25 - 12)) == val {
    *found = 11;
    return 11;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 12;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 31) << (25 - 5)) == val {
    *found = 12;
    return 12;
  }
  tmp = tmp_next;
  if ((tmp >> 5) & 33554431) == val {
    *found = 13;
    return 13;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 8388607) << (25 - 23)) == val {
    *found = 14;
    return 14;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 23;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (25 - 16)) == val {
    *found = 15;
    return 15;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 511) << (25 - 9)) == val {
    *found = 16;
    return 16;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 9;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (25 - 2)) == val {
    *found = 17;
    return 17;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 33554431) == val {
    *found = 18;
    return 18;
  }
  let tmp2 = tmp >> 27;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1048575) << (25 - 20)) == val {
    *found = 19;
    return 19;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 8191) << (25 - 13)) == val {
    *found = 20;
    return 20;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 13;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (25 - 6)) == val {
    *found = 21;
    return 21;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 33554431) == val {
    *found = 22;
    return 22;
  }
  let tmp2 = tmp >> 31;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16777215) << (25 - 24)) == val {
    *found = 23;
    return 23;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 131071) << (25 - 17)) == val {
    *found = 24;
    return 24;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 17;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1023) << (25 - 10)) == val {
    *found = 25;
    return 25;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 10;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 7) << (25 - 3)) == val {
    *found = 26;
    return 26;
  }
  tmp = tmp_next;
  if ((tmp >> 3) & 33554431) == val {
    *found = 27;
    return 27;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 2097151) << (25 - 21)) == val {
    *found = 28;
    return 28;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 21;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16383) << (25 - 14)) == val {
    *found = 29;
    return 29;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 14;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 127) << (25 - 7)) == val {
    *found = 30;
    return 30;
  }
  tmp = tmp_next;
  if ((tmp >> 7) & 33554431) == val {
    *found = 31;
    return 31;
  }
  return offset as u32;
}
pub fn linsearch25_16(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 33554431) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 25;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 262143) << (25 - 18)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 18;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 2047) << (25 - 11)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 11;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (25 - 4)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 33554431) == val {
    *found = 4;
    return 4;
  }
  let tmp2 = tmp >> 29;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4194303) << (25 - 22)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 32767) << (25 - 15)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 15;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (25 - 8)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 8;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1) << (25 - 1)) == val {
    *found = 8;
    return 8;
  }
  tmp = tmp_next;
  if ((tmp >> 1) & 33554431) == val {
    *found = 9;
    return 9;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 524287) << (25 - 19)) == val {
    *found = 10;
    return 10;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 19;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (25 - 12)) == val {
    *found = 11;
    return 11;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 12;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 31) << (25 - 5)) == val {
    *found = 12;
    return 12;
  }
  tmp = tmp_next;
  if ((tmp >> 5) & 33554431) == val {
    *found = 13;
    return 13;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 8388607) << (25 - 23)) == val {
    *found = 14;
    return 14;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 23;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (25 - 16)) == val {
    *found = 15;
    return 15;
  }
  tmp = tmp_next;
  return (offset - 2) as u32;
}
pub fn linsearch25_8(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 33554431) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 25;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 262143) << (25 - 18)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 18;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 2047) << (25 - 11)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 11;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (25 - 4)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 33554431) == val {
    *found = 4;
    return 4;
  }
  let tmp2 = tmp >> 29;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4194303) << (25 - 22)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 32767) << (25 - 15)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 15;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (25 - 8)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  return (offset - 3) as u32;
}
pub fn linsearch26_32(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 67108863) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1048575) << (26 - 20)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16383) << (26 - 14)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 14;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (26 - 8)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 8;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (26 - 2)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 67108863) == val {
    *found = 5;
    return 5;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4194303) << (26 - 22)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (26 - 16)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1023) << (26 - 10)) == val {
    *found = 8;
    return 8;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 10;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (26 - 4)) == val {
    *found = 9;
    return 9;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 67108863) == val {
    *found = 10;
    return 10;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16777215) << (26 - 24)) == val {
    *found = 11;
    return 11;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 262143) << (26 - 18)) == val {
    *found = 12;
    return 12;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 18;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (26 - 12)) == val {
    *found = 13;
    return 13;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 12;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (26 - 6)) == val {
    *found = 14;
    return 14;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 67108863) == val {
    *found = 15;
    return 15;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 67108863) == val {
    *found = 16;
    return 16;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1048575) << (26 - 20)) == val {
    *found = 17;
    return 17;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16383) << (26 - 14)) == val {
    *found = 18;
    return 18;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 14;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (26 - 8)) == val {
    *found = 19;
    return 19;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 8;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (26 - 2)) == val {
    *found = 20;
    return 20;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 67108863) == val {
    *found = 21;
    return 21;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4194303) << (26 - 22)) == val {
    *found = 22;
    return 22;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (26 - 16)) == val {
    *found = 23;
    return 23;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1023) << (26 - 10)) == val {
    *found = 24;
    return 24;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 10;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (26 - 4)) == val {
    *found = 25;
    return 25;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 67108863) == val {
    *found = 26;
    return 26;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16777215) << (26 - 24)) == val {
    *found = 27;
    return 27;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 262143) << (26 - 18)) == val {
    *found = 28;
    return 28;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 18;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (26 - 12)) == val {
    *found = 29;
    return 29;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 12;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (26 - 6)) == val {
    *found = 30;
    return 30;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 67108863) == val {
    *found = 31;
    return 31;
  }
  return offset as u32;
}
pub fn linsearch26_16(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 67108863) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1048575) << (26 - 20)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16383) << (26 - 14)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 14;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (26 - 8)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 8;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (26 - 2)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 67108863) == val {
    *found = 5;
    return 5;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4194303) << (26 - 22)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (26 - 16)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1023) << (26 - 10)) == val {
    *found = 8;
    return 8;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 10;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (26 - 4)) == val {
    *found = 9;
    return 9;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 67108863) == val {
    *found = 10;
    return 10;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16777215) << (26 - 24)) == val {
    *found = 11;
    return 11;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 262143) << (26 - 18)) == val {
    *found = 12;
    return 12;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 18;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (26 - 12)) == val {
    *found = 13;
    return 13;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 12;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (26 - 6)) == val {
    *found = 14;
    return 14;
  }
  tmp = tmp_next;
  if ((tmp >> 6) & 67108863) == val {
    *found = 15;
    return 15;
  }
  return offset as u32;
}
pub fn linsearch26_8(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 67108863) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1048575) << (26 - 20)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16383) << (26 - 14)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 14;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (26 - 8)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 8;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (26 - 2)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 67108863) == val {
    *found = 5;
    return 5;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4194303) << (26 - 22)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (26 - 16)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  return (offset - 2) as u32;
}
pub fn linsearch27_32(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 134217727) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 27;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4194303) << (27 - 22)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 131071) << (27 - 17)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 17;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (27 - 12)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 12;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 127) << (27 - 7)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 7;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (27 - 2)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 134217727) == val {
    *found = 6;
    return 6;
  }
  let tmp2 = tmp >> 29;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16777215) << (27 - 24)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 524287) << (27 - 19)) == val {
    *found = 8;
    return 8;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 19;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16383) << (27 - 14)) == val {
    *found = 9;
    return 9;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 14;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 511) << (27 - 9)) == val {
    *found = 10;
    return 10;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 9;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (27 - 4)) == val {
    *found = 11;
    return 11;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 134217727) == val {
    *found = 12;
    return 12;
  }
  let tmp2 = tmp >> 31;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 67108863) << (27 - 26)) == val {
    *found = 13;
    return 13;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 2097151) << (27 - 21)) == val {
    *found = 14;
    return 14;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 21;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (27 - 16)) == val {
    *found = 15;
    return 15;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 2047) << (27 - 11)) == val {
    *found = 16;
    return 16;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 11;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (27 - 6)) == val {
    *found = 17;
    return 17;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 6;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1) << (27 - 1)) == val {
    *found = 18;
    return 18;
  }
  tmp = tmp_next;
  if ((tmp >> 1) & 134217727) == val {
    *found = 19;
    return 19;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 8388607) << (27 - 23)) == val {
    *found = 20;
    return 20;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 23;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 262143) << (27 - 18)) == val {
    *found = 21;
    return 21;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 18;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 8191) << (27 - 13)) == val {
    *found = 22;
    return 22;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 13;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (27 - 8)) == val {
    *found = 23;
    return 23;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 8;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 7) << (27 - 3)) == val {
    *found = 24;
    return 24;
  }
  tmp = tmp_next;
  if ((tmp >> 3) & 134217727) == val {
    *found = 25;
    return 25;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 33554431) << (27 - 25)) == val {
    *found = 26;
    return 26;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 25;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1048575) << (27 - 20)) == val {
    *found = 27;
    return 27;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 32767) << (27 - 15)) == val {
    *found = 28;
    return 28;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 15;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1023) << (27 - 10)) == val {
    *found = 29;
    return 29;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 10;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 31) << (27 - 5)) == val {
    *found = 30;
    return 30;
  }
  tmp = tmp_next;
  if ((tmp >> 5) & 134217727) == val {
    *found = 31;
    return 31;
  }
  return offset as u32;
}
pub fn linsearch27_16(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 134217727) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 27;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4194303) << (27 - 22)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 131071) << (27 - 17)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 17;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (27 - 12)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 12;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 127) << (27 - 7)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 7;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (27 - 2)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 134217727) == val {
    *found = 6;
    return 6;
  }
  let tmp2 = tmp >> 29;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16777215) << (27 - 24)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 524287) << (27 - 19)) == val {
    *found = 8;
    return 8;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 19;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16383) << (27 - 14)) == val {
    *found = 9;
    return 9;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 14;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 511) << (27 - 9)) == val {
    *found = 10;
    return 10;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 9;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (27 - 4)) == val {
    *found = 11;
    return 11;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 134217727) == val {
    *found = 12;
    return 12;
  }
  let tmp2 = tmp >> 31;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 67108863) << (27 - 26)) == val {
    *found = 13;
    return 13;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 2097151) << (27 - 21)) == val {
    *found = 14;
    return 14;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 21;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (27 - 16)) == val {
    *found = 15;
    return 15;
  }
  tmp = tmp_next;
  return (offset - 2) as u32;
}
pub fn linsearch27_8(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 134217727) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 27;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4194303) << (27 - 22)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 131071) << (27 - 17)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 17;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (27 - 12)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 12;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 127) << (27 - 7)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 7;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (27 - 2)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 134217727) == val {
    *found = 6;
    return 6;
  }
  let tmp2 = tmp >> 29;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16777215) << (27 - 24)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  return (offset - 1) as u32;
}
pub fn linsearch28_32(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 268435455) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16777215) << (28 - 24)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1048575) << (28 - 20)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (28 - 16)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (28 - 12)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 12;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (28 - 8)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 8;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (28 - 4)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 268435455) == val {
    *found = 7;
    return 7;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 268435455) == val {
    *found = 8;
    return 8;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16777215) << (28 - 24)) == val {
    *found = 9;
    return 9;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1048575) << (28 - 20)) == val {
    *found = 10;
    return 10;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (28 - 16)) == val {
    *found = 11;
    return 11;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (28 - 12)) == val {
    *found = 12;
    return 12;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 12;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (28 - 8)) == val {
    *found = 13;
    return 13;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 8;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (28 - 4)) == val {
    *found = 14;
    return 14;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 268435455) == val {
    *found = 15;
    return 15;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 268435455) == val {
    *found = 16;
    return 16;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16777215) << (28 - 24)) == val {
    *found = 17;
    return 17;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1048575) << (28 - 20)) == val {
    *found = 18;
    return 18;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (28 - 16)) == val {
    *found = 19;
    return 19;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (28 - 12)) == val {
    *found = 20;
    return 20;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 12;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (28 - 8)) == val {
    *found = 21;
    return 21;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 8;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (28 - 4)) == val {
    *found = 22;
    return 22;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 268435455) == val {
    *found = 23;
    return 23;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 268435455) == val {
    *found = 24;
    return 24;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16777215) << (28 - 24)) == val {
    *found = 25;
    return 25;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1048575) << (28 - 20)) == val {
    *found = 26;
    return 26;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (28 - 16)) == val {
    *found = 27;
    return 27;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (28 - 12)) == val {
    *found = 28;
    return 28;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 12;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (28 - 8)) == val {
    *found = 29;
    return 29;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 8;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (28 - 4)) == val {
    *found = 30;
    return 30;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 268435455) == val {
    *found = 31;
    return 31;
  }
  return offset as u32;
}
pub fn linsearch28_16(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 268435455) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16777215) << (28 - 24)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1048575) << (28 - 20)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (28 - 16)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (28 - 12)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 12;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (28 - 8)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 8;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (28 - 4)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 268435455) == val {
    *found = 7;
    return 7;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 268435455) == val {
    *found = 8;
    return 8;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16777215) << (28 - 24)) == val {
    *found = 9;
    return 9;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1048575) << (28 - 20)) == val {
    *found = 10;
    return 10;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (28 - 16)) == val {
    *found = 11;
    return 11;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (28 - 12)) == val {
    *found = 12;
    return 12;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 12;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (28 - 8)) == val {
    *found = 13;
    return 13;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 8;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (28 - 4)) == val {
    *found = 14;
    return 14;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 268435455) == val {
    *found = 15;
    return 15;
  }
  return offset as u32;
}
pub fn linsearch28_8(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 268435455) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16777215) << (28 - 24)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1048575) << (28 - 20)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (28 - 16)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (28 - 12)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 12;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (28 - 8)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 8;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (28 - 4)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  if ((tmp >> 4) & 268435455) == val {
    *found = 7;
    return 7;
  }
  return offset as u32;
}
pub fn linsearch29_32(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 536870911) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 29;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 67108863) << (29 - 26)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 8388607) << (29 - 23)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 23;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1048575) << (29 - 20)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 131071) << (29 - 17)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 17;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16383) << (29 - 14)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 14;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 2047) << (29 - 11)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 11;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (29 - 8)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 8;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 31) << (29 - 5)) == val {
    *found = 8;
    return 8;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 5;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (29 - 2)) == val {
    *found = 9;
    return 9;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 536870911) == val {
    *found = 10;
    return 10;
  }
  let tmp2 = tmp >> 31;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 268435455) << (29 - 28)) == val {
    *found = 11;
    return 11;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 33554431) << (29 - 25)) == val {
    *found = 12;
    return 12;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 25;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4194303) << (29 - 22)) == val {
    *found = 13;
    return 13;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 524287) << (29 - 19)) == val {
    *found = 14;
    return 14;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 19;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (29 - 16)) == val {
    *found = 15;
    return 15;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 8191) << (29 - 13)) == val {
    *found = 16;
    return 16;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 13;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1023) << (29 - 10)) == val {
    *found = 17;
    return 17;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 10;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 127) << (29 - 7)) == val {
    *found = 18;
    return 18;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 7;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (29 - 4)) == val {
    *found = 19;
    return 19;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 4;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1) << (29 - 1)) == val {
    *found = 20;
    return 20;
  }
  tmp = tmp_next;
  if ((tmp >> 1) & 536870911) == val {
    *found = 21;
    return 21;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 134217727) << (29 - 27)) == val {
    *found = 22;
    return 22;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 27;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16777215) << (29 - 24)) == val {
    *found = 23;
    return 23;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 2097151) << (29 - 21)) == val {
    *found = 24;
    return 24;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 21;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 262143) << (29 - 18)) == val {
    *found = 25;
    return 25;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 18;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 32767) << (29 - 15)) == val {
    *found = 26;
    return 26;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 15;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (29 - 12)) == val {
    *found = 27;
    return 27;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 12;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 511) << (29 - 9)) == val {
    *found = 28;
    return 28;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 9;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (29 - 6)) == val {
    *found = 29;
    return 29;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 6;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 7) << (29 - 3)) == val {
    *found = 30;
    return 30;
  }
  tmp = tmp_next;
  if ((tmp >> 3) & 536870911) == val {
    *found = 31;
    return 31;
  }
  return offset as u32;
}
pub fn linsearch29_16(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 536870911) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 29;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 67108863) << (29 - 26)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 8388607) << (29 - 23)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 23;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1048575) << (29 - 20)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 131071) << (29 - 17)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 17;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16383) << (29 - 14)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 14;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 2047) << (29 - 11)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 11;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (29 - 8)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 8;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 31) << (29 - 5)) == val {
    *found = 8;
    return 8;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 5;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (29 - 2)) == val {
    *found = 9;
    return 9;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 536870911) == val {
    *found = 10;
    return 10;
  }
  let tmp2 = tmp >> 31;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 268435455) << (29 - 28)) == val {
    *found = 11;
    return 11;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 33554431) << (29 - 25)) == val {
    *found = 12;
    return 12;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 25;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4194303) << (29 - 22)) == val {
    *found = 13;
    return 13;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 524287) << (29 - 19)) == val {
    *found = 14;
    return 14;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 19;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (29 - 16)) == val {
    *found = 15;
    return 15;
  }
  tmp = tmp_next;
  return (offset - 2) as u32;
}
pub fn linsearch29_8(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 536870911) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 29;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 67108863) << (29 - 26)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 8388607) << (29 - 23)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 23;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1048575) << (29 - 20)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 131071) << (29 - 17)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 17;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16383) << (29 - 14)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 14;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 2047) << (29 - 11)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 11;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (29 - 8)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  return (offset - 3) as u32;
}
pub fn linsearch30_32(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 1073741823) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 268435455) << (30 - 28)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 67108863) << (30 - 26)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16777215) << (30 - 24)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4194303) << (30 - 22)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1048575) << (30 - 20)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 262143) << (30 - 18)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 18;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (30 - 16)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16383) << (30 - 14)) == val {
    *found = 8;
    return 8;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 14;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (30 - 12)) == val {
    *found = 9;
    return 9;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 12;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1023) << (30 - 10)) == val {
    *found = 10;
    return 10;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 10;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (30 - 8)) == val {
    *found = 11;
    return 11;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 8;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (30 - 6)) == val {
    *found = 12;
    return 12;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 6;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (30 - 4)) == val {
    *found = 13;
    return 13;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 4;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (30 - 2)) == val {
    *found = 14;
    return 14;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 1073741823) == val {
    *found = 15;
    return 15;
  }
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 1073741823) == val {
    *found = 16;
    return 16;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 268435455) << (30 - 28)) == val {
    *found = 17;
    return 17;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 67108863) << (30 - 26)) == val {
    *found = 18;
    return 18;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16777215) << (30 - 24)) == val {
    *found = 19;
    return 19;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4194303) << (30 - 22)) == val {
    *found = 20;
    return 20;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1048575) << (30 - 20)) == val {
    *found = 21;
    return 21;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 262143) << (30 - 18)) == val {
    *found = 22;
    return 22;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 18;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (30 - 16)) == val {
    *found = 23;
    return 23;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16383) << (30 - 14)) == val {
    *found = 24;
    return 24;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 14;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (30 - 12)) == val {
    *found = 25;
    return 25;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 12;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1023) << (30 - 10)) == val {
    *found = 26;
    return 26;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 10;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (30 - 8)) == val {
    *found = 27;
    return 27;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 8;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (30 - 6)) == val {
    *found = 28;
    return 28;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 6;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (30 - 4)) == val {
    *found = 29;
    return 29;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 4;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (30 - 2)) == val {
    *found = 30;
    return 30;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 1073741823) == val {
    *found = 31;
    return 31;
  }
  return offset as u32;
}
pub fn linsearch30_16(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 1073741823) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 268435455) << (30 - 28)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 67108863) << (30 - 26)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16777215) << (30 - 24)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4194303) << (30 - 22)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1048575) << (30 - 20)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 262143) << (30 - 18)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 18;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (30 - 16)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16383) << (30 - 14)) == val {
    *found = 8;
    return 8;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 14;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (30 - 12)) == val {
    *found = 9;
    return 9;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 12;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1023) << (30 - 10)) == val {
    *found = 10;
    return 10;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 10;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (30 - 8)) == val {
    *found = 11;
    return 11;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 8;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (30 - 6)) == val {
    *found = 12;
    return 12;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 6;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (30 - 4)) == val {
    *found = 13;
    return 13;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 4;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (30 - 2)) == val {
    *found = 14;
    return 14;
  }
  tmp = tmp_next;
  if ((tmp >> 2) & 1073741823) == val {
    *found = 15;
    return 15;
  }
  return offset as u32;
}
pub fn linsearch30_8(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 1073741823) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 268435455) << (30 - 28)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 67108863) << (30 - 26)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16777215) << (30 - 24)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4194303) << (30 - 22)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1048575) << (30 - 20)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 262143) << (30 - 18)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 18;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (30 - 16)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  return (offset - 2) as u32;
}
pub fn linsearch31_32(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 2147483647) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 31;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1073741823) << (31 - 30)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 536870911) << (31 - 29)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 29;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 268435455) << (31 - 28)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 134217727) << (31 - 27)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 27;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 67108863) << (31 - 26)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 33554431) << (31 - 25)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 25;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16777215) << (31 - 24)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 8388607) << (31 - 23)) == val {
    *found = 8;
    return 8;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 23;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4194303) << (31 - 22)) == val {
    *found = 9;
    return 9;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 2097151) << (31 - 21)) == val {
    *found = 10;
    return 10;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 21;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1048575) << (31 - 20)) == val {
    *found = 11;
    return 11;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 524287) << (31 - 19)) == val {
    *found = 12;
    return 12;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 19;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 262143) << (31 - 18)) == val {
    *found = 13;
    return 13;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 18;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 131071) << (31 - 17)) == val {
    *found = 14;
    return 14;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 17;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (31 - 16)) == val {
    *found = 15;
    return 15;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 16;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 32767) << (31 - 15)) == val {
    *found = 16;
    return 16;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 15;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16383) << (31 - 14)) == val {
    *found = 17;
    return 17;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 14;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 8191) << (31 - 13)) == val {
    *found = 18;
    return 18;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 13;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4095) << (31 - 12)) == val {
    *found = 19;
    return 19;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 12;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 2047) << (31 - 11)) == val {
    *found = 20;
    return 20;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 11;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1023) << (31 - 10)) == val {
    *found = 21;
    return 21;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 10;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 511) << (31 - 9)) == val {
    *found = 22;
    return 22;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 9;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 255) << (31 - 8)) == val {
    *found = 23;
    return 23;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 8;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 127) << (31 - 7)) == val {
    *found = 24;
    return 24;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 7;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 63) << (31 - 6)) == val {
    *found = 25;
    return 25;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 6;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 31) << (31 - 5)) == val {
    *found = 26;
    return 26;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 5;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 15) << (31 - 4)) == val {
    *found = 27;
    return 27;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 4;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 7) << (31 - 3)) == val {
    *found = 28;
    return 28;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 3;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 3) << (31 - 2)) == val {
    *found = 29;
    return 29;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 2;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1) << (31 - 1)) == val {
    *found = 30;
    return 30;
  }
  tmp = tmp_next;
  if ((tmp >> 1) & 2147483647) == val {
    *found = 31;
    return 31;
  }
  return offset as u32;
}
pub fn linsearch31_16(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 2147483647) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 31;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1073741823) << (31 - 30)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 536870911) << (31 - 29)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 29;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 268435455) << (31 - 28)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 134217727) << (31 - 27)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 27;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 67108863) << (31 - 26)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 33554431) << (31 - 25)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 25;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16777215) << (31 - 24)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 24;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 8388607) << (31 - 23)) == val {
    *found = 8;
    return 8;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 23;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 4194303) << (31 - 22)) == val {
    *found = 9;
    return 9;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 22;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 2097151) << (31 - 21)) == val {
    *found = 10;
    return 10;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 21;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1048575) << (31 - 20)) == val {
    *found = 11;
    return 11;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 20;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 524287) << (31 - 19)) == val {
    *found = 12;
    return 12;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 19;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 262143) << (31 - 18)) == val {
    *found = 13;
    return 13;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 18;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 131071) << (31 - 17)) == val {
    *found = 14;
    return 14;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 17;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 65535) << (31 - 16)) == val {
    *found = 15;
    return 15;
  }
  tmp = tmp_next;
  return (offset - 2) as u32;
}
pub fn linsearch31_8(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let mut tmp: u32 = 0;
  let mut offset: usize = 0;
  let mut inittmp = 1;
  let mut val = value - base;
  tmp = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if ((tmp >> 0) & 2147483647) == val {
    *found = 0;
    return 0;
  }
  let tmp2 = tmp >> 31;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 1073741823) << (31 - 30)) == val {
    *found = 1;
    return 1;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 30;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 536870911) << (31 - 29)) == val {
    *found = 2;
    return 2;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 29;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 268435455) << (31 - 28)) == val {
    *found = 3;
    return 3;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 28;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 134217727) << (31 - 27)) == val {
    *found = 4;
    return 4;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 27;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 67108863) << (31 - 26)) == val {
    *found = 5;
    return 5;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 26;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 33554431) << (31 - 25)) == val {
    *found = 6;
    return 6;
  }
  tmp = tmp_next;
  let tmp2 = tmp >> 25;
  let tmp_next = u32::from_ne_bytes(input[offset..offset+4].try_into().unwrap());
  offset += 4;
  if (tmp2 | (tmp_next & 16777215) << (31 - 24)) == val {
    *found = 7;
    return 7;
  }
  tmp = tmp_next;
  return (offset - 1) as u32;
}
pub fn linsearch32_32(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let val = value - base;
  for i in 0..32 {
    let curr = u32::from_ne_bytes(input[i*4..(i+1)*4].try_into().unwrap());
    if curr == val {
      *found = i as i32;
      return 0;
    }
  }
  return 32 * 4;
}
pub fn linsearch32_16(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let val = value - base;
  for i in 0..16 {
    let curr = u32::from_ne_bytes(input[i*4..(i+1)*4].try_into().unwrap());
    if curr == val {
      *found = i as i32;
      return 0;
    }
  }
  return 16 * 4;
}
pub fn linsearch32_8(base: u32, input: &[u8], value: u32, found: &mut i32) -> u32 {
  let val = value - base;
  for i in 0..8 {
    let curr = u32::from_ne_bytes(input[i*4..(i+1)*4].try_into().unwrap());
    if curr == val {
      *found = i as i32;
      return 0;
    }
  }
  return 8 * 4;
}
pub type PackFn = fn(u32, &[u32], &mut [u8]) -> u32;
pub type UnpackFn = fn(u32, &[u8], &mut [u32]) -> u32;
pub type PackXFn = fn(u32, &[u32], &mut [u8], u32) -> u32;
pub type UnpackXFn = fn(u32, &[u8], &mut [u32], u32) -> u32;
pub type LinFn = fn(u32, &[u8], u32, &mut i32) -> u32;

pub static FOR_PACK32: [PackFn; 33] = [
  pack0_32,
  pack1_32,
  pack2_32,
  pack3_32,
  pack4_32,
  pack5_32,
  pack6_32,
  pack7_32,
  pack8_32,
  pack9_32,
  pack10_32,
  pack11_32,
  pack12_32,
  pack13_32,
  pack14_32,
  pack15_32,
  pack16_32,
  pack17_32,
  pack18_32,
  pack19_32,
  pack20_32,
  pack21_32,
  pack22_32,
  pack23_32,
  pack24_32,
  pack25_32,
  pack26_32,
  pack27_32,
  pack28_32,
  pack29_32,
  pack30_32,
  pack31_32,
  pack32_32,
];

pub static FOR_UNPACK32: [UnpackFn; 33] = [
  unpack0_32,
  unpack1_32,
  unpack2_32,
  unpack3_32,
  unpack4_32,
  unpack5_32,
  unpack6_32,
  unpack7_32,
  unpack8_32,
  unpack9_32,
  unpack10_32,
  unpack11_32,
  unpack12_32,
  unpack13_32,
  unpack14_32,
  unpack15_32,
  unpack16_32,
  unpack17_32,
  unpack18_32,
  unpack19_32,
  unpack20_32,
  unpack21_32,
  unpack22_32,
  unpack23_32,
  unpack24_32,
  unpack25_32,
  unpack26_32,
  unpack27_32,
  unpack28_32,
  unpack29_32,
  unpack30_32,
  unpack31_32,
  unpack32_32,
];

pub static FOR_PACK16: [PackFn; 33] = [
  pack0_16,
  pack1_16,
  pack2_16,
  pack3_16,
  pack4_16,
  pack5_16,
  pack6_16,
  pack7_16,
  pack8_16,
  pack9_16,
  pack10_16,
  pack11_16,
  pack12_16,
  pack13_16,
  pack14_16,
  pack15_16,
  pack16_16,
  pack17_16,
  pack18_16,
  pack19_16,
  pack20_16,
  pack21_16,
  pack22_16,
  pack23_16,
  pack24_16,
  pack25_16,
  pack26_16,
  pack27_16,
  pack28_16,
  pack29_16,
  pack30_16,
  pack31_16,
  pack32_16,
];

pub static FOR_UNPACK16: [UnpackFn; 33] = [
  unpack0_16,
  unpack1_16,
  unpack2_16,
  unpack3_16,
  unpack4_16,
  unpack5_16,
  unpack6_16,
  unpack7_16,
  unpack8_16,
  unpack9_16,
  unpack10_16,
  unpack11_16,
  unpack12_16,
  unpack13_16,
  unpack14_16,
  unpack15_16,
  unpack16_16,
  unpack17_16,
  unpack18_16,
  unpack19_16,
  unpack20_16,
  unpack21_16,
  unpack22_16,
  unpack23_16,
  unpack24_16,
  unpack25_16,
  unpack26_16,
  unpack27_16,
  unpack28_16,
  unpack29_16,
  unpack30_16,
  unpack31_16,
  unpack32_16,
];

pub static FOR_PACK8: [PackFn; 33] = [
  pack0_8,
  pack1_8,
  pack2_8,
  pack3_8,
  pack4_8,
  pack5_8,
  pack6_8,
  pack7_8,
  pack8_8,
  pack9_8,
  pack10_8,
  pack11_8,
  pack12_8,
  pack13_8,
  pack14_8,
  pack15_8,
  pack16_8,
  pack17_8,
  pack18_8,
  pack19_8,
  pack20_8,
  pack21_8,
  pack22_8,
  pack23_8,
  pack24_8,
  pack25_8,
  pack26_8,
  pack27_8,
  pack28_8,
  pack29_8,
  pack30_8,
  pack31_8,
  pack32_8,
];

pub static FOR_UNPACK8: [UnpackFn; 33] = [
  unpack0_8,
  unpack1_8,
  unpack2_8,
  unpack3_8,
  unpack4_8,
  unpack5_8,
  unpack6_8,
  unpack7_8,
  unpack8_8,
  unpack9_8,
  unpack10_8,
  unpack11_8,
  unpack12_8,
  unpack13_8,
  unpack14_8,
  unpack15_8,
  unpack16_8,
  unpack17_8,
  unpack18_8,
  unpack19_8,
  unpack20_8,
  unpack21_8,
  unpack22_8,
  unpack23_8,
  unpack24_8,
  unpack25_8,
  unpack26_8,
  unpack27_8,
  unpack28_8,
  unpack29_8,
  unpack30_8,
  unpack31_8,
  unpack32_8,
];

pub static FOR_PACKX: [PackXFn; 33] = [
  pack0_x,
  pack1_x,
  pack2_x,
  pack3_x,
  pack4_x,
  pack5_x,
  pack6_x,
  pack7_x,
  pack8_x,
  pack9_x,
  pack10_x,
  pack11_x,
  pack12_x,
  pack13_x,
  pack14_x,
  pack15_x,
  pack16_x,
  pack17_x,
  pack18_x,
  pack19_x,
  pack20_x,
  pack21_x,
  pack22_x,
  pack23_x,
  pack24_x,
  pack25_x,
  pack26_x,
  pack27_x,
  pack28_x,
  pack29_x,
  pack30_x,
  pack31_x,
  pack32_x,
];

pub static FOR_UNPACKX: [UnpackXFn; 33] = [
  unpack0_x,
  unpack1_x,
  unpack2_x,
  unpack3_x,
  unpack4_x,
  unpack5_x,
  unpack6_x,
  unpack7_x,
  unpack8_x,
  unpack9_x,
  unpack10_x,
  unpack11_x,
  unpack12_x,
  unpack13_x,
  unpack14_x,
  unpack15_x,
  unpack16_x,
  unpack17_x,
  unpack18_x,
  unpack19_x,
  unpack20_x,
  unpack21_x,
  unpack22_x,
  unpack23_x,
  unpack24_x,
  unpack25_x,
  unpack26_x,
  unpack27_x,
  unpack28_x,
  unpack29_x,
  unpack30_x,
  unpack31_x,
  unpack32_x,
];

pub static FOR_LIN32: [LinFn; 33] = [
  linsearch0_32,
  linsearch1_32,
  linsearch2_32,
  linsearch3_32,
  linsearch4_32,
  linsearch5_32,
  linsearch6_32,
  linsearch7_32,
  linsearch8_32,
  linsearch9_32,
  linsearch10_32,
  linsearch11_32,
  linsearch12_32,
  linsearch13_32,
  linsearch14_32,
  linsearch15_32,
  linsearch16_32,
  linsearch17_32,
  linsearch18_32,
  linsearch19_32,
  linsearch20_32,
  linsearch21_32,
  linsearch22_32,
  linsearch23_32,
  linsearch24_32,
  linsearch25_32,
  linsearch26_32,
  linsearch27_32,
  linsearch28_32,
  linsearch29_32,
  linsearch30_32,
  linsearch31_32,
  linsearch32_32,
];

pub static FOR_LIN16: [LinFn; 33] = [
  linsearch0_16,
  linsearch1_16,
  linsearch2_16,
  linsearch3_16,
  linsearch4_16,
  linsearch5_16,
  linsearch6_16,
  linsearch7_16,
  linsearch8_16,
  linsearch9_16,
  linsearch10_16,
  linsearch11_16,
  linsearch12_16,
  linsearch13_16,
  linsearch14_16,
  linsearch15_16,
  linsearch16_16,
  linsearch17_16,
  linsearch18_16,
  linsearch19_16,
  linsearch20_16,
  linsearch21_16,
  linsearch22_16,
  linsearch23_16,
  linsearch24_16,
  linsearch25_16,
  linsearch26_16,
  linsearch27_16,
  linsearch28_16,
  linsearch29_16,
  linsearch30_16,
  linsearch31_16,
  linsearch32_16,
];

pub static FOR_LIN8: [LinFn; 33] = [
  linsearch0_8,
  linsearch1_8,
  linsearch2_8,
  linsearch3_8,
  linsearch4_8,
  linsearch5_8,
  linsearch6_8,
  linsearch7_8,
  linsearch8_8,
  linsearch9_8,
  linsearch10_8,
  linsearch11_8,
  linsearch12_8,
  linsearch13_8,
  linsearch14_8,
  linsearch15_8,
  linsearch16_8,
  linsearch17_8,
  linsearch18_8,
  linsearch19_8,
  linsearch20_8,
  linsearch21_8,
  linsearch22_8,
  linsearch23_8,
  linsearch24_8,
  linsearch25_8,
  linsearch26_8,
  linsearch27_8,
  linsearch28_8,
  linsearch29_8,
  linsearch30_8,
  linsearch31_8,
  linsearch32_8,
];

pub type LinXFn = fn(u32, &[u8], u32, u32, &mut i32) -> u32;
pub static FOR_LINX: [LinXFn; 33] = [
  linsearch0_x,
  linsearch1_x,
  linsearch2_x,
  linsearch3_x,
  linsearch4_x,
  linsearch5_x,
  linsearch6_x,
  linsearch7_x,
  linsearch8_x,
  linsearch9_x,
  linsearch10_x,
  linsearch11_x,
  linsearch12_x,
  linsearch13_x,
  linsearch14_x,
  linsearch15_x,
  linsearch16_x,
  linsearch17_x,
  linsearch18_x,
  linsearch19_x,
  linsearch20_x,
  linsearch21_x,
  linsearch22_x,
  linsearch23_x,
  linsearch24_x,
  linsearch25_x,
  linsearch26_x,
  linsearch27_x,
  linsearch28_x,
  linsearch29_x,
  linsearch30_x,
  linsearch31_x,
  linsearch32_x,
];


use crate::aes::{NB};
use std::arch::x86_64::__m128i;

const BASE64_TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64_encode(input: &[u8], len: usize) -> String {
    let mut output = String::new();
    let mut i = 0;
    while i < len {
        let octet_a = if i < len { input[i] as u32 } else { 0 }; i += 1;
        let octet_b = if i < len { input[i] as u32 } else { 0 }; i += 1;
        let octet_c = if i < len { input[i] as u32 } else { 0 }; i += 1;

        let triple = (octet_a << 16) | (octet_b << 8) | octet_c;

        output.push(BASE64_TABLE[((triple >> 18) & 0x3F) as usize] as char);
        output.push(BASE64_TABLE[((triple >> 12) & 0x3F) as usize] as char);
        output.push(BASE64_TABLE[((triple >> 6) & 0x3F) as usize] as char);
        output.push(BASE64_TABLE[(triple & 0x3F) as usize] as char);
    }

    let rem = len % 3;
    if rem > 0 {
        let padding = 3 - rem;
        for _ in 0..padding {
            output.pop();
            output.push('=');
        }
    }

    output
}

pub fn g_mult_sse_byte(_first: u8, _second: u8) -> u8 {
    unimplemented!()
}

pub fn g_mult_sse(_first: __m128i, _second: __m128i) -> __m128i {
    unimplemented!()
}

pub fn columns_sse(_state: &mut [[u8; NB]; 4]) {
    unimplemented!()
}
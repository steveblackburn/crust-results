use crate::aes::{NB, NK, NR, SBOX, RCON};

pub fn add(state: &mut [[u8; NB]; 4], round_key: &[[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] ^= round_key[j][i];
        }
    }
}

pub fn expansion(key: &[u8], w: &mut [u8]) {
    let nk_4 = NK * 4;
    w[..nk_4].copy_from_slice(&key[..nk_4]);

    unsafe {
        let mut i = NK;
        let mut temp_bytes = [0u8; 16];


        
        while i < NB * (NR + 1) {
            // Load 16 bytes from w[4 * (i - 1)]
            let w_prev_ptr = w.as_ptr().add(4 * (i - 1)) as *const core::arch::x86_64::__m128i;
            let mut temp = core::arch::x86_64::_mm_loadu_si128(w_prev_ptr);

            if i % NK == 0 {
                // _mm_shuffle_epi32
                temp = core::arch::x86_64::_mm_shuffle_epi32(temp, (3 << 6) | (0 << 4) | (1 << 2) | 2);
                core::arch::x86_64::_mm_storeu_si128(temp_bytes.as_mut_ptr() as *mut _, temp);
                for j in 0..4 {
                    temp_bytes[j] = SBOX[temp_bytes[j] as usize];
                }
                temp_bytes[0] ^= RCON[i / NK];
                temp = core::arch::x86_64::_mm_loadu_si128(temp_bytes.as_ptr() as *const _);
            } else if NK > 6 && (i % NK == 4) {
                core::arch::x86_64::_mm_storeu_si128(temp_bytes.as_mut_ptr() as *mut _, temp);
                for j in 0..4 {
                    temp_bytes[j] = SBOX[temp_bytes[j] as usize];
                }
                temp = core::arch::x86_64::_mm_loadu_si128(temp_bytes.as_ptr() as *const _);
            }

            let w_i_nk_ptr = w.as_ptr().add(4 * (i - NK)) as *const core::arch::x86_64::__m128i;
            let w_i_nk = core::arch::x86_64::_mm_loadu_si128(w_i_nk_ptr);
            temp = core::arch::x86_64::_mm_xor_si128(temp, w_i_nk);
            core::arch::x86_64::_mm_storeu_si128(w.as_mut_ptr().add(4 * i) as *mut _, temp);

            i += 4;
        }
    }
}
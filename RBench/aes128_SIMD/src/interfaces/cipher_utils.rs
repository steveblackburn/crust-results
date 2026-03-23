use crate::aes::{NB, SBOX, RSBOX};

pub fn g_mult(mut first: u8, mut second: u8) -> u8 {
    let mut p: u8 = 0;
    for _ in 0..8 {
        if (second & 1) != 0 {
            p ^= first;
        }

        let hi_bit_set = first & 0x80;
        first <<= 1;
        if hi_bit_set != 0 {
            first ^= 0x1b;
        }
        second >>= 1;
    }
    p
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    unsafe {
        for i in 0..4 {
            let row_ptr = state[i].as_ptr() as *const core::arch::x86_64::__m128i;
            let mut row = core::arch::x86_64::_mm_loadu_si128(row_ptr);
            let row_bytes = &mut *(&mut row as *mut core::arch::x86_64::__m128i as *mut [u8; 16]);
            for j in 0..NB {
                core::arch::x86_64::_mm_prefetch(SBOX.as_ptr().add(row_bytes[j] as usize) as *const i8, core::arch::x86_64::_MM_HINT_T0);
                row_bytes[j] = SBOX[row_bytes[j] as usize];
            }
            core::arch::x86_64::_mm_storeu_si128(state[i].as_mut_ptr() as *mut core::arch::x86_64::__m128i, row);
        }
        core::arch::x86_64::_mm_sfence();
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    unsafe {
        for i in 0..4 {
            let row_ptr = state[i].as_ptr() as *const core::arch::x86_64::__m128i;
            let mut row = core::arch::x86_64::_mm_loadu_si128(row_ptr);
            let row_bytes = &mut *(&mut row as *mut core::arch::x86_64::__m128i as *mut [u8; 16]);
            for j in 0..NB {
                core::arch::x86_64::_mm_prefetch(RSBOX.as_ptr().add(row_bytes[j] as usize) as *const i8, core::arch::x86_64::_MM_HINT_T0);
                row_bytes[j] = RSBOX[row_bytes[j] as usize];
            }
            core::arch::x86_64::_mm_storeu_si128(state[i].as_mut_ptr() as *mut core::arch::x86_64::__m128i, row);
        }
        core::arch::x86_64::_mm_sfence();
    }
}
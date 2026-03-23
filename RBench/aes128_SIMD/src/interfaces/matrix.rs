use crate::aes::NB;
use crate::cipher_utils::g_mult;

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    unsafe {
        for c in 0..NB {
            core::arch::x86_64::_mm_prefetch(state[0].as_ptr().add(c + NB) as *const i8, core::arch::x86_64::_MM_HINT_T0);
            temp_state[0][c] = g_mult(0x02, state[0][c]) ^ g_mult(0x03, state[1][c]) ^ state[2][c] ^ state[3][c];
            temp_state[1][c] = state[0][c] ^ g_mult(0x02, state[1][c]) ^ g_mult(0x03, state[2][c]) ^ state[3][c];
            temp_state[2][c] = state[0][c] ^ state[1][c] ^ g_mult(0x02, state[2][c]) ^ g_mult(0x03, state[3][c]);
            temp_state[3][c] = g_mult(0x03, state[0][c]) ^ state[1][c] ^ state[2][c] ^ g_mult(0x02, state[3][c]);
        }
        for i in 0..4 {
            core::arch::x86_64::_mm_prefetch(temp_state[i].as_ptr() as *const i8, core::arch::x86_64::_MM_HINT_T0);
        }
        *state = temp_state;
        core::arch::x86_64::_mm_sfence();
    }
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    unsafe {
        for c in 0..NB {
            core::arch::x86_64::_mm_prefetch(state[0].as_ptr().add(c + NB) as *const i8, core::arch::x86_64::_MM_HINT_T0);
            temp_state[0][c] = g_mult(0x0e, state[0][c]) ^ g_mult(0x0b, state[1][c]) ^ g_mult(0x0d, state[2][c]) ^ g_mult(0x09, state[3][c]);
            temp_state[1][c] = g_mult(0x09, state[0][c]) ^ g_mult(0x0e, state[1][c]) ^ g_mult(0x0b, state[2][c]) ^ g_mult(0x0d, state[3][c]);
            temp_state[2][c] = g_mult(0x0d, state[0][c]) ^ g_mult(0x09, state[1][c]) ^ g_mult(0x0e, state[2][c]) ^ g_mult(0x0b, state[3][c]);
            temp_state[3][c] = g_mult(0x0b, state[0][c]) ^ g_mult(0x0d, state[1][c]) ^ g_mult(0x09, state[2][c]) ^ g_mult(0x0e, state[3][c]);
        }
        for i in 0..4 {
            core::arch::x86_64::_mm_prefetch(temp_state[i].as_ptr() as *const i8, core::arch::x86_64::_MM_HINT_T0);
        }
        *state = temp_state;
        core::arch::x86_64::_mm_sfence();
    }
}
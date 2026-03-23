use crate::aes::{NB, NR, shift, inv_shift};
use crate::cipher_utils::{sub, inv_sub};
use crate::matrix::{columns, inv_columns};
use crate::keys::add;

pub fn cipher(in_data: &[u8; 16], out: &mut [u8; 16], w: &[u8]) {
    let mut state = [[0u8; NB]; 4];
    for i in 0..16 {
        state[i % 4][i / 4] = in_data[i];
    }

    unsafe {
        let round_key_0 = &*(w.as_ptr() as *const [[u8; NB]; 4]);
        add(&mut state, round_key_0);

        for round in 1..NR {
            sub(&mut state);
            shift(&mut state);
            columns(&mut state);
            
            let round_key = &*(w.as_ptr().add(round * 16) as *const [[u8; NB]; 4]);
            add(&mut state, round_key);
        }

        sub(&mut state);
        shift(&mut state);
        let round_key_nr = &*(w.as_ptr().add(NR * 16) as *const [[u8; NB]; 4]);
        add(&mut state, round_key_nr);
    }

    for i in 0..16 {
        out[i] = state[i % 4][i / 4];
    }
}

pub fn inv_cipher(in_data: &[u8; 16], out: &mut [u8; 16], w: &[u8]) {
    let mut state = [[0u8; NB]; 4];
    for i in 0..16 {
        state[i % 4][i / 4] = in_data[i];
    }

    unsafe {
        let round_key_nr = &*(w.as_ptr().add(NR * 16) as *const [[u8; NB]; 4]);
        add(&mut state, round_key_nr);

        for round in (1..NR).rev() {
            inv_shift(&mut state);
            inv_sub(&mut state);
            let round_key = &*(w.as_ptr().add(round * 16) as *const [[u8; NB]; 4]);
            add(&mut state, round_key);
            inv_columns(&mut state);
        }

        inv_shift(&mut state);
        inv_sub(&mut state);
        let round_key_0 = &*(w.as_ptr() as *const [[u8; NB]; 4]);
        add(&mut state, round_key_0);
    }

    for i in 0..16 {
        out[i] = state[i % 4][i / 4];
    }
}
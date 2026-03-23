use aes128_SIMD::keys::{expansion, add};
use aes128_SIMD::cipher_utils::sub;
use aes128_SIMD::matrix::columns;
use aes128_SIMD::aes::{NB, shift};

fn print_state(label: &str, state: &[[u8; NB]; 4]) {
    print!("{}: [", label);
    for i in 0..4 {
        for j in 0..NB {
            print!("{}, ", state[i][j]);
        }
    }
    println!("]");
}

fn main() {
    let key: [u8; 16] = [0x2b, 0x7e, 0x15, 0x16, 0x28, 0xae, 0xd2, 0xa6, 0xab, 0xf7, 0x15, 0x88, 0x09, 0xcf, 0x4f, 0x3c];
    let mut w: [u8; 176] = [0; 176];
    expansion(&key, &mut w);

    let in_data: [u8; 16] = [0x32, 0x43, 0xf6, 0xa8, 0x88, 0x5a, 0x30, 0x8d, 0x31, 0x31, 0x98, 0xa2, 0xe0, 0x37, 0x07, 0x34];
    let mut state = [[0u8; NB]; 4];
    for i in 0..16 {
        state[i % 4][i / 4] = in_data[i];
    }

    unsafe {
        let round_key_0 = &*(w.as_ptr() as *const [[u8; NB]; 4]);
        add(&mut state, round_key_0);
        print_state("Add 0", &state);

        for round in 1..aes128_SIMD::aes::NR {
            sub(&mut state);
            shift(&mut state);
            columns(&mut state);
            
            let round_key = &*(w.as_ptr().add(round * 16) as *const [[u8; NB]; 4]);
            add(&mut state, round_key);
            print_state(&format!("Add {}", round), &state);
        }


        sub(&mut state);
        shift(&mut state);
        let round_key_nr = &*(w.as_ptr().add(aes128_SIMD::aes::NR * 16) as *const [[u8; NB]; 4]);
        add(&mut state, round_key_nr);

        print_state("Before Final", &state);

        let mut out = [0u8; 16];
        for i in 0..16 {
            out[i] = state[i % 4][i / 4];
        }
        println!("Final: {:?}", out);
    }
}





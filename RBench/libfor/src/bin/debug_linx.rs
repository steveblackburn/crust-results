use libfor::forLib;
use libfor::for_gen;

fn generate_input(base: u32, length: u32, bits: u32) -> Vec<u32> {
    let mut inbuf = vec![0; length as usize];
    let max = (1 << bits) - 1;
    for i in 0..length {
        inbuf[i as usize] = if bits == 0 {
            base
        } else if bits == 32 {
            base + i
        } else {
            base + (i % max)
        };
    }
    inbuf
}

fn main() {
    let bits = 8;
    let base = 10;
    let length = 5;
    let in_data = generate_input(base, 8, bits); // size 8 as in test.rs
    
    let mut out = vec![0u8; 1024];
    let mut tmp = vec![0u32; 1024];

    // packx
    let s1 = for_gen::FOR_PACKX[bits as usize](base, &in_data, &mut out, length);
    println!("packx size returned: {}", s1);

    for i in 0..length as usize {
        let mut found = -1;
        for_gen::FOR_LINX[bits as usize](base, &out, length, in_data[i], &mut found);
        println!("Lin search for index {}: val = {}, found_idx = {}", i, in_data[i], found);
    }
}

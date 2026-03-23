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
    let bits = 5;
    let base = 10;
    let length = 7;
    let in_data = generate_input(base, 8, bits); // size 8 as in test.rs
    
    let mut out = vec![0u8; 1024];
    let mut tmp = vec![0u32; 1024];


    // packx
    let s1 = for_gen::FOR_PACKX[bits as usize](base, &in_data, &mut out, length as u32);
    println!("packx size returned: {}", s1);

    // unpackx
    let s2 = for_gen::FOR_UNPACKX[bits as usize](base, &out, &mut tmp, length as u32);
    println!("unpackx size returned: {}, unpacked index 6: {}", s2, tmp[6]);


    for i in 0..length as usize {
        let mut found = -1;
        for_gen::FOR_LINX[bits as usize](base, &out, length as u32, in_data[i], &mut found);
        println!("Lin search for index {}: val = {}, found_idx = {}", i, in_data[i], found);
    }
}

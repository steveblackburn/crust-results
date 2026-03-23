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
    let bits = 4;
    let base = 10;
    let length = 32;
    let in_data = generate_input(base, length, bits);
    println!("in_data: {:?}", in_data);

    
    let mut out = vec![0u8; 1024];
    let mut tmp = vec![0u32; 1024];

    // pack
    let s1 = for_gen::FOR_PACK32[bits as usize](base, &in_data, &mut out);
    println!("pack size returned: {}", s1);

    // unpack
    let s2 = for_gen::FOR_UNPACK32[bits as usize](base, &out, &mut tmp);
    println!("unpack size returned: {}", s2);

    for i in 0..length {
        let mut found = -1;
        let ret = for_gen::FOR_LIN32[bits as usize](base, &out, in_data[i as usize], &mut found);
        println!("Lin search for index {}: val = {}, found_idx = {}, return_val = {}", i, in_data[i as usize], found, ret);
    }
}

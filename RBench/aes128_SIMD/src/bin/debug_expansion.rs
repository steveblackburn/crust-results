use aes128_SIMD::keys::expansion;

fn main() {
    let key: [u8; 16] = [0x2b, 0x7e, 0x15, 0x16, 0x28, 0xae, 0xd2, 0xa6, 0xab, 0xf7, 0x15, 0x88, 0x09, 0xcf, 0x4f, 0x3c];
    let mut w: [u8; 176] = [0; 176];
    expansion(&key, &mut w);
    
    print!("w = [");
    for i in 0..176 {
        print!("{}, ", w[i]);
    }
    println!("]");
}

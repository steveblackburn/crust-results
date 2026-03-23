use std::cmp::Ordering;
use rand::Rng;

#[test]
fn test_round() {
    println!("Testing roundup32() / roundup64()");
    assert_eq!(carrays::carrays::gca_roundup32(0), 0);
    assert_eq!(carrays::carrays::gca_roundup64(0), 0);
    assert_eq!(carrays::carrays::gca_roundup32(1), 1);
    assert_eq!(carrays::carrays::gca_roundup64(1), 1);
    assert_eq!(carrays::carrays::gca_roundup32(2), 2);
    assert_eq!(carrays::carrays::gca_roundup64(2), 2);
    assert_eq!(carrays::carrays::gca_roundup32(3), 4);
    assert_eq!(carrays::carrays::gca_roundup64(3), 4);
}

#[test]
fn test_gcd() {
    println!("Testing calculating GCD...");
    for i in 0..100 {
        assert_eq!(carrays::carrays::gca_calc_gcd(i, i), i);
    }
}

#[test]
fn test_circbuf() {
    println!("Testing CircBuf...");
    let mut buf = carrays::circ_array::CircBuf::new(4, 16); 
    
    let res = buf.unshift();
    res.copy_from_slice(&20i32.to_ne_bytes());
    
    let res = buf.unshift();
    res.copy_from_slice(&30i32.to_ne_bytes());
    
    let res = buf.push();
    res.copy_from_slice(&10i32.to_ne_bytes());
    
    let res = buf.pop();
    let val = i32::from_ne_bytes(res.try_into().unwrap());
    assert_eq!(val, 10);
    
    let res = buf.shift();
    let val = i32::from_ne_bytes(res.try_into().unwrap());
    assert_eq!(val, 30);
    
    let res = buf.pop();
    let val = i32::from_ne_bytes(res.try_into().unwrap());
    assert_eq!(val, 20);
    
    buf.dealloc();
}

fn main() {}



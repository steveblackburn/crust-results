use std::cmp::Ordering;
use std::mem;

pub fn gca_roundup32(mut x: u32) -> u32 {
    if x == 0 { return 0; }
    x -= 1;
    x |= x >> 1;
    x |= x >> 2;
    x |= x >> 4;
    x |= x >> 8;
    x |= x >> 16;
    x += 1;
    x
}

pub fn gca_roundup64(mut x: u64) -> u64 {
    if x == 0 { return 0; }
    x -= 1;
    x |= x >> 1;
    x |= x >> 2;
    x |= x >> 4;
    x |= x >> 8;
    x |= x >> 16;
    x |= x >> 32;
    x += 1;
    x
}

pub fn gca_calc_gcd(mut a: u32, mut b: u32) -> u32 {
    if a == 0 { return b; }
    if b == 0 { return a; }
    let mut shift = 0;
    while ((a | b) & 1) == 0 {
        a >>= 1;
        b >>= 1;
        shift += 1;
    }
    while (a & 1) == 0 {
        a >>= 1;
    }
    while b != 0 {
        while (b & 1) == 0 {
            b >>= 1;
        }
        if a > b {
            mem::swap(&mut a, &mut b);
        }
        b -= a;
    }
    a << shift
}

pub fn gca_capacity<'a>(ptr: &'a mut Vec<u8>, size: &'a mut usize, es: usize, new_size: usize) -> Option<&'a mut Vec<u8>> {
    if new_size > *size {
        let mut rounded_size = new_size as u64;
        if rounded_size > 0 {
            rounded_size -= 1;
            rounded_size |= rounded_size >> 1;
            rounded_size |= rounded_size >> 2;
            rounded_size |= rounded_size >> 4;
            rounded_size |= rounded_size >> 8;
            rounded_size |= rounded_size >> 16;
            rounded_size |= rounded_size >> 32;
            rounded_size += 1;
        }
        let byte_size = (rounded_size as usize) * es;
        if byte_size > ptr.len() {
            ptr.resize(byte_size, 0);
        }
        *size = rounded_size as usize;
    }
    Some(ptr)
}

pub fn gca_swapm(a: &mut [u8], b: &mut [u8]) {
    a.swap_with_slice(b);
}

pub fn gca_cycle_left(ptr: &mut [u8], n: usize, es: usize, shift: usize) {
    if n <= 1 || shift == 0 { return; }
    let s = shift % n;
    if s == 0 { return; }
    ptr[..(n * es)].rotate_left(s * es);
}

pub fn gca_cycle_right(ptr: &mut [u8], n: usize, es: usize, shift: usize) {
    if n <= 1 || shift == 0 { return; }
    let s = shift % n;
    if s == 0 { return; }
    ptr[..(n * es)].rotate_right(s * es);
}

pub fn gca_reverse(ptr: &mut [u8], n: usize, es: usize) {
    if n <= 1 || es == 0 { return; }
    for i in 0..(n / 2) {
        let left_idx = i * es;
        let right_idx = (n - 1 - i) * es;
        let (left, right) = ptr.split_at_mut(right_idx);
        let a = &mut left[left_idx..left_idx + es];
        let b = &mut right[..es];
        a.swap_with_slice(b);
    }
}

pub fn gca_is_sorted<T, F>(base: &[T], compar: F) -> bool
where
F: Fn(&T, &T) -> Ordering,
{
    for i in 1..base.len() {
        if compar(&base[i-1], &base[i]) == Ordering::Greater {
            return false;
        }
    }
    true
}

pub fn gca_is_rsorted<T, F>(base: &[T], compar: F) -> bool
where
F: Fn(&T, &T) -> Ordering,
{
    for i in 1..base.len() {
        if compar(&base[i-1], &base[i]) == Ordering::Less {
            return false;
        }
    }
    true
}

pub fn gca_max<T, F>(base: &[T], compar: F) -> Option<&T>
where
F: Fn(&T, &T) -> Ordering,
{
    if base.is_empty() { return None; }
    let mut max = &base[0];
    for item in &base[1..] {
        if compar(max, item) == Ordering::Less {
            max = item;
        }
    }
    Some(max)
}

pub fn gca_min<T, F>(base: &[T], compar: F) -> Option<&T>
where
F: Fn(&T, &T) -> Ordering,
{
    if base.is_empty() { return None; }
    let mut min = &base[0];
    for item in &base[1..] {
        if compar(min, item) == Ordering::Greater {
            min = item;
        }
    }
    Some(min)
}
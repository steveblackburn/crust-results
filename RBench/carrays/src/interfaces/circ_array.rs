use std::alloc::{alloc, dealloc, realloc, Layout};
use std::ptr::{self, NonNull};
use std::slice;
use std::mem;

pub struct CircBuf {
    el: usize,
    start: usize,
    n: usize,
    size: usize,
    mask: usize,
    b: NonNull<u8>,
}

impl CircBuf {
    pub fn new(el: usize, size: usize) -> Self {
        let mut rounded_size = size as u64;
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
        let size = rounded_size as usize;
        let layout = Layout::from_size_align(size * el, 1).unwrap();
        let ptr = unsafe { alloc(layout) };
        CircBuf {
            el,
            start: 0,
            n: 0,
            size,
            mask: if size > 0 { size - 1 } else { 0 },
            b: NonNull::new(ptr).unwrap(),
        }
    }

    pub fn dealloc(&mut self) {
        let layout = Layout::from_size_align(self.size * self.el, 1).unwrap();
        unsafe { dealloc(self.b.as_ptr(), layout) };
    }

    pub fn resize(&mut self, size: usize) {
        assert!(size > self.size && (size & (size - 1)) == 0);
        let old_layout = Layout::from_size_align(self.size * self.el, 1).unwrap();
        let new_size_bytes = self.el * size;
        let ptr = unsafe { realloc(self.b.as_ptr(), old_layout, new_size_bytes) };
        self.b = NonNull::new(ptr).unwrap();

        if self.start + self.n > self.size {
            let nend = self.size - self.start;
            let nbeg = (self.start + self.n) & self.mask;
            unsafe {
                if nend < nbeg {
                    ptr::copy(
                        self.b.as_ptr().add(self.el * (self.size - nend)),
                        self.b.as_ptr().add(self.el * (size - nend)),
                        self.el * nend
                    );
                } else {
                    ptr::copy(
                        self.b.as_ptr(),
                        self.b.as_ptr().add(self.el * self.size),
                        self.el * nbeg
                    );
                }
            }
        }
        self.size = size;
        self.mask = size - 1;
    }

    pub fn capacity(&mut self, size: usize) {
        if size > self.size {
            let mut rounded_size = size as u64;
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
            self.resize(rounded_size as usize);
        }
    }

    pub fn push(&mut self) -> &mut [u8] {
        if self.n == self.size {
            self.resize(self.size * 2);
        }
        self.start = if self.start > 0 { self.start - 1 } else { self.size - 1 };
        self.n += 1;
        let ptr = self.get_mut(0);
        ptr.fill(0);
        ptr
    }

    pub fn pop(&mut self) -> &mut [u8] {
        assert!(self.n > 0);
        let old = self.start;
        self.start = (self.start + 1) & self.mask;
        self.n -= 1;
        unsafe {
            slice::from_raw_parts_mut(self.b.as_ptr().add(self.el * old), self.el)
        }
    }

    pub fn unshift(&mut self) -> &mut [u8] {
        if self.n == self.size {
            self.resize(self.size * 2);
        }
        let n = self.n;
        self.n += 1;
        let ptr = self.get_mut(n);
        ptr.fill(0);
        ptr
    }


    pub fn shift(&mut self) -> &mut [u8] {
        assert!(self.n > 0);
        self.n -= 1;
        self.get_mut(self.n)
    }

    pub fn norm(&mut self) {
        if self.start + self.n > self.size {
            let newstart = (self.size - self.n) / 2;
            let nleft = self.start + self.n - self.size;
            let nright = self.size - self.start;
            unsafe {
                if nleft <= newstart {
                    ptr::copy(
                        self.b.as_ptr().add(self.el * self.start),
                        self.b.as_ptr().add(self.el * newstart),
                        self.el * nright
                    );
                    ptr::copy(
                        self.b.as_ptr(),
                        self.b.as_ptr().add(self.el * (newstart + nright)),
                        self.el * nleft
                    );
                } else {
                    let total_bytes = self.size * self.el;
                    let full_slice = slice::from_raw_parts_mut(self.b.as_ptr(), total_bytes);
                    let shift_bytes = (self.start - newstart) * self.el;
                    full_slice.rotate_left(shift_bytes);
                }
            }
            self.start = newstart;
        }
    }

    fn get_mut(&mut self, idx: usize) -> &mut [u8] {
        let pos = (self.start + idx) & self.mask;
        unsafe {
            slice::from_raw_parts_mut(self.b.as_ptr().add(self.el * pos), self.el)
        }
    }
}

fn roundup64(mut x: u64) -> u64 {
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

fn gca_cycle_left(ptr: &mut [u8], n: usize, es: usize, shift: usize) {
    if n <= 1 || shift == 0 { return; }
    let s = shift % n;
    if s == 0 { return; }
    ptr[..(n * es)].rotate_left(s * es);
}

fn gca_calc_gcd(mut a: u32, mut b: u32) -> u32 {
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
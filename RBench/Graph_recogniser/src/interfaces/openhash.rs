use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use crate::log::{LogType, Logger};
use crate::check;
use crate::hash::hash;
const LOAD_FACTOR: f32 = 0.6;
#[cfg(debug_assertions)]
const EPS: f32 = 1e-3;
pub struct OpenEntry {
    key: Option<&'static str>,
    data: Option<&'static str>,
}
pub struct OpenHashTable {
    cur_size: usize,
    max_size: usize,
    arr: Vec<OpenEntry>,
}
impl OpenHashTable {
    pub fn new(initial_size: usize) -> Arc<RwLock<Self>> {
        Arc::new(RwLock::new(OpenHashTable {
            cur_size: 0,
            max_size: initial_size,
            arr: (0..initial_size).map(|_| OpenEntry { key: None, data: None }).collect(),
        }))
    }
    fn query(&self, key: &str) -> usize {
        let mut h = hash(key);
        loop {
            let idx = (h as usize) % self.max_size;
            let entry = &self.arr[idx];
            if entry.key.is_none() || entry.key.unwrap() == key {
                return idx;
            }
            h = crate::hash::rehash(h);
        }
    }
    pub fn insert(&mut self, key: &'static str, data: &'static str) {
        let load_factor_before = self.cur_size as f32 / self.max_size as f32;
        #[cfg(debug_assertions)]
        {
            if load_factor_before > LOAD_FACTOR + EPS {
                panic!("Density is above load factor + eps.");
            }
        }
        self.cur_size += 1;
        let load_factor = self.cur_size as f32 / self.max_size as f32;
        if load_factor > LOAD_FACTOR {
            let old_arr = std::mem::replace(&mut self.arr, Vec::new());
            let old_max_size = self.max_size;
            self.max_size *= 2;
            self.arr = (0..self.max_size).map(|_| OpenEntry { key: None, data: None }).collect();
            for entry in old_arr {
                if let Some(k) = entry.key {
                    let idx = self.query(k);
                    self.arr[idx] = entry;
                }
            }
        }
        let idx = self.query(key);
        self.arr[idx] = OpenEntry { key: Some(key), data: Some(data) };
    }
    pub fn find(&self, key: &str) -> Option<&'static str> {
        let idx = self.query(key);
        let entry = &self.arr[idx];
        if entry.key.is_some() {
            entry.data
        } else {
            None
        }
    }
    pub fn free_open_hash_table(&mut self) {}
}
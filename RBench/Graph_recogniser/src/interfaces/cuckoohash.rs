use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use crate::log::{LogType, Logger};
use crate::check;
use crate::hash::hash;
const LOAD_FACTOR: f32 = 1.0;
#[cfg(debug_assertions)]
const EPS: f32 = 1e-3;
pub struct CuckooEntry {
    key: Option<&'static str>,
    data: Option<&'static str>,
    marker: u32,
}
pub struct CuckooHashTable {
    cur_size: u32,
    cur_marker: u32,
    max_size: u32,
    first_arr: Vec<CuckooEntry>,
    second_arr: Vec<CuckooEntry>,
}
impl CuckooHashTable {
    pub fn new(initial_size: usize) -> Arc<RwLock<Self>> {
        let size = initial_size / 2;
        Arc::new(RwLock::new(CuckooHashTable {
            cur_size: 0,
            cur_marker: 0,
            max_size: size as u32,
            first_arr: (0..size).map(|_| CuckooEntry { key: None, data: None, marker: 0 }).collect(),
            second_arr: (0..size).map(|_| CuckooEntry { key: None, data: None, marker: 0 }).collect(),
        }))
    }
    fn recreate(&mut self, new_size: u32) {
        let old_first = std::mem::replace(&mut self.first_arr, Vec::new());
        let old_second = std::mem::replace(&mut self.second_arr, Vec::new());
        // let old_size = self.max_size; // Not used

        self.cur_size = 0;
        self.cur_marker = 0;
        self.max_size = new_size;
        self.first_arr = (0..new_size as usize).map(|_| CuckooEntry { key: None, data: None, marker: 0 }).collect();
        self.second_arr = (0..new_size as usize).map(|_| CuckooEntry { key: None, data: None, marker: 0 }).collect();

        for entry in old_first {
            if let Some(k) = entry.key {
                self.insert(k, entry.data.unwrap());
            }
        }
        for entry in old_second {
            if let Some(k) = entry.key {
                self.insert(k, entry.data.unwrap());
            }
        }
    }
    fn resize(&mut self) {
        self.recreate(self.max_size * 2);
    }
    fn refill(&mut self) {
        self.recreate(self.max_size + 1);
    }
    fn try_to_store(&mut self, key: &'static str, data: &'static str, is_first: bool, idx: usize) -> bool {
        let entry = if is_first { &mut self.first_arr[idx] } else { &mut self.second_arr[idx] };
        if entry.key.is_none() {
            entry.key = Some(key);
            entry.data = Some(data);
            true
        } else {
            false
        }
    }
    pub fn insert(&mut self, mut key: &'static str, mut data: &'static str) {
        if (self.cur_size as f32 + 1.0) > (self.max_size as f32 * 2.0 * LOAD_FACTOR) {
            self.resize();
        }
        self.cur_marker += 1;
        self.cur_size += 1;

        let h = crate::hash::hash(key);
        let mut first_idx = (h as usize) % self.max_size as usize;
        if self.try_to_store(key, data, true, first_idx) { return; }

        let mut second_idx = (h as usize) % self.max_size as usize;
        if self.try_to_store(key, data, false, second_idx) { return; }

        loop {
            // Evict first array
            let (old_key, old_data);
            {
                let entry1 = &mut self.first_arr[first_idx];
                old_key = entry1.key.unwrap();
                old_data = entry1.data.unwrap();
                entry1.key = Some(key);
                entry1.data = Some(data);
                entry1.marker = self.cur_marker;
            }
            key = old_key;
            data = old_data;

            let h_new = crate::hash::hash(key);
            second_idx = (h_new as usize) % self.max_size as usize;
            if self.second_arr[second_idx].marker == self.cur_marker {
                self.refill();
                self.insert(key, data);
                break;
            }
            if self.try_to_store(key, data, false, second_idx) { break; }

            // Evict second array
            let (old_key2, old_data2);
            {
                let entry2 = &mut self.second_arr[second_idx];
                old_key2 = entry2.key.unwrap();
                old_data2 = entry2.data.unwrap();
                entry2.key = Some(key);
                entry2.data = Some(data);
                entry2.marker = self.cur_marker;
            }
            key = old_key2;
            data = old_data2;

            let h_new2 = crate::hash::hash(key);
            first_idx = (h_new2 as usize) % self.max_size as usize;
            if self.first_arr[first_idx].marker == self.cur_marker {
                self.refill();
                self.insert(key, data);
                break;
            }
            if self.try_to_store(key, data, true, first_idx) { break; }
        }
    }
    pub fn find(&self, key: &str) -> Option<&'static str> {
        let h = crate::hash::hash(key);
        let first_idx = (h as usize) % self.max_size as usize;
        let entry1 = &self.first_arr[first_idx];
        if entry1.key.is_some() && entry1.key.unwrap() == key {
            return entry1.data;
        }
        let second_idx = (h as usize) % self.max_size as usize;
        let entry2 = &self.second_arr[second_idx];
        if entry2.key.is_some() && entry2.key.unwrap() == key {
            return entry2.data;
        }
        None
    }
    fn free_cukoo_hash_table(self) {}
}
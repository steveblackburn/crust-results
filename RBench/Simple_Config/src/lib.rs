pub struct CfgColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CfgVal {
    String(String),
    Bool(bool),
    Int(i32),
    Float(f32),
    Color(CfgColor),
}

impl Debug for CfgColor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "rgba({}, {}, {}, {})", self.r, self.g, self.b, self.a)
    }
}

impl Clone for CfgColor {
    fn clone(&self) -> Self {
        CfgColor { r: self.r, g: self.g, b: self.b, a: self.a }
    }
}

impl PartialEq for CfgColor {
    fn eq(&self, other: &Self) -> bool {
        self.r == other.r && self.g == other.g && self.b == other.b && self.a == other.a
    }
}

use std::fmt::Debug;

pub struct CfgEntry {
    pub key: String,
    pub val: CfgVal,
}

pub struct Cfg {
    pub entries: Vec<CfgEntry>,
}

impl Cfg {
    pub fn new() -> Self {
        Cfg { entries: Vec::new() }
    }

    pub fn get_val(&self, key: &str) -> Option<&CfgVal> {
        for entry in self.entries.iter().rev() {
            if entry.key == key {
                return Some(&entry.val);
            }
        }
        None
    }

    pub fn get_string(&self, key: &str, fallback: &str) -> String {
        if let Some(CfgVal::String(s)) = self.get_val(key) {
            s.clone()
        } else {
            fallback.to_string()
        }
    }

    pub fn get_bool(&self, key: &str, fallback: bool) -> bool {
        if let Some(CfgVal::Bool(b)) = self.get_val(key) {
            *b
        } else {
            fallback
        }
    }

    pub fn get_int(&self, key: &str, fallback: i32) -> i32 {
        if let Some(CfgVal::Int(i)) = self.get_val(key) {
            *i
        } else {
            fallback
        }
    }

    pub fn get_float(&self, key: &str, fallback: f32) -> f32 {
        if let Some(CfgVal::Float(f)) = self.get_val(key) {
            *f
        } else {
            fallback
        }
    }

    pub fn get_color(&self, key: &str, fallback: CfgColor) -> CfgColor {
        if let Some(CfgVal::Color(c)) = self.get_val(key) {
            c.clone()
        } else {
            fallback
        }
    }
}

pub mod parser;
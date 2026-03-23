pub const EXIT: u8 = 0x00;
pub const PUSH: u8 = 0x01;
pub const ADD: u8 = 0x02;
pub const SUB: u8 = 0x03;
pub const MULT: u8 = 0x04;
pub const DIV: u8 = 0x05;
pub const COMP: u8 = 0x06;
pub const INP: u8 = 0x07;
pub const OUT: u8 = 0x08;
pub const GOTO: u8 = 0x09;
pub const DUP: u8 = 0x0A;

pub const EQ: u8 = 0x01;
pub const NEQ: u8 = 0x02;
pub const LT: u8 = 0x03;
pub const LE: u8 = 0x04;
pub const GT: u8 = 0x05;
pub const GE: u8 = 0x06;

pub const INT: u8 = 0x01;
pub const CHR: u8 = 0x02;

pub struct SlothProgram {
    pub codes: Vec<u8>,
}

pub mod parser;
pub mod vm;

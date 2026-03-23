use crate::{Cfg, CfgColor, CfgEntry, CfgVal};

pub struct Scanner<'a> {
    src: &'a str,
    len: usize,
    cur: usize,
}

impl<'a> Scanner<'a> {
    pub fn new(src: &'a str) -> Self {
        Scanner {
            src,
            len: src.len(),
            cur: 0,
        }
    }

    fn is_at_end(&self) -> bool {
        self.cur >= self.len
    }

    fn peek(&self) -> char {
        if self.is_at_end() {
            '\0'
        } else {
            self.src.as_bytes()[self.cur] as char
        }
    }

    fn peek_next(&self) -> char {
        if self.cur + 1 >= self.len {
            '\0'
        } else {
            self.src.as_bytes()[self.cur + 1] as char
        }
    }

    fn advance(&mut self) -> char {
        let ch = self.peek();
        self.cur += 1;
        ch
    }

    fn skip_whitespace(&mut self) {
        while !self.is_at_end() && self.peek().is_whitespace() {
            self.advance();
        }
    }

    fn skip_blank(&mut self) {
        while !self.is_at_end() && self.peek().is_whitespace() && self.peek() != '\n' {
            self.advance();
        }
    }

    fn skip_comment(&mut self) {
        if !self.is_at_end() && self.peek() == '#' {
            while !self.is_at_end() && self.peek() != '\n' {
                self.advance();
            }
        }
    }

    fn skip_whitespace_and_comments(&mut self) {
        while !self.is_at_end() && (self.peek().is_whitespace() || self.peek() == '#') {
            self.skip_whitespace();
            self.skip_comment();
        }
    }

    fn match_literal(&self, literal: &str) -> bool {
        if self.cur + literal.len() > self.len {
            return false;
        }
        &self.src[self.cur..self.cur + literal.len()] == literal
    }

    fn consume_literal(&mut self, literal: &str) -> bool {
        if self.match_literal(literal) {
            self.cur += literal.len();
            true
        } else {
            false
        }
    }
}

#[derive(Debug)]
pub struct CfgError {
    pub row: i32,
    pub col: i32,
    pub msg: String,
}

pub fn cfg_parse(src: &str, cfg: &mut Cfg) -> Result<(), CfgError> {
    let mut s = Scanner::new(src);
    s.skip_whitespace_and_comments();

    while !s.is_at_end() {
        let entry = parse_entry(&mut s)?;
        cfg.entries.push(entry);
        s.skip_whitespace_and_comments();
    }

    Ok(())
}

fn parse_entry(s: &mut Scanner) -> Result<CfgEntry, CfgError> {
    let key = parse_key(s)?;
    consume_colon(s)?;
    let val = parse_value(s)?;

    s.skip_blank();
    if !s.is_at_end() && s.peek() == '#' {
        s.skip_comment();
    }

    if !s.is_at_end() && s.peek() != '\n' {
        return Err(CfgError {
            row: 0, // Simplified row/col tracking for now
            col: 0,
            msg: format!("unexpected character '{}'", s.peek()),
        });
    }

    if !s.is_at_end() {
        s.advance(); // consume '\n'
    }

    Ok(CfgEntry { key, val })
}

fn parse_key(s: &mut Scanner) -> Result<String, CfgError> {
    s.skip_blank();
    let start = s.cur;
    while !s.is_at_end() && is_key(s.peek()) {
        s.advance();
    }
    let end = s.cur;

    if start == end {
        return Err(CfgError { row: 0, col: 0, msg: "missing key".to_string() });
    }

    Ok(s.src[start..end].to_string())
}

fn is_key(ch: char) -> bool {
    ch.is_alphabetic() || ch == '.' || ch == '_'
}

fn consume_colon(s: &mut Scanner) -> Result<(), CfgError> {
    s.skip_blank();
    if s.is_at_end() || s.peek() != ':' {
        return Err(CfgError { row: 0, col: 0, msg: "':' expected".to_string() });
    }
    s.advance();
    Ok(())
}

fn parse_value(s: &mut Scanner) -> Result<CfgVal, CfgError> {
    s.skip_blank();
    if s.is_at_end() || s.peek() == '\n' {
        return Err(CfgError { row: 0, col: 0, msg: "missing value".to_string() });
    }

    let c = s.peek();
    if c == '"' {
        parse_string(s)
    } else if c.is_alphabetic() {
        parse_literal(s)
    } else if c.is_digit(10) || c == '-' {
        parse_number(s)
    } else {
        Err(CfgError { row: 0, col: 0, msg: "invalid value".to_string() })
    }
}

fn parse_string(s: &mut Scanner) -> Result<CfgVal, CfgError> {
    s.advance(); // consume '"'
    let start = s.cur;
    while !s.is_at_end() && s.peek() != '"' {
        s.advance();
    }

    if s.is_at_end() {
        return Err(CfgError { row: 0, col: 0, msg: "closing '\"' expected".to_string() });
    }

    let end = s.cur;
    s.advance(); // consume closing '"'

    Ok(CfgVal::String(s.src[start..end].to_string()))
}

fn parse_literal(s: &mut Scanner) -> Result<CfgVal, CfgError> {
    if s.consume_literal("true") {
        Ok(CfgVal::Bool(true))
    } else if s.consume_literal("false") {
        Ok(CfgVal::Bool(false))
    } else if s.match_literal("rgba") {
        parse_rgba(s)
    } else {
        Err(CfgError { row: 0, col: 0, msg: "invalid literal".to_string() })
    }
}

fn parse_rgba(s: &mut Scanner) -> Result<CfgVal, CfgError> {
    s.consume_literal("rgba");
    s.skip_blank();
    if s.is_at_end() || s.peek() != '(' {
        return Err(CfgError { row: 0, col: 0, msg: "'(' expected".to_string() });
    }
    s.advance(); // consume '('

    let mut rgb = [0u8; 3];
    for i in 0..3 {
        s.skip_blank();
        let num = consume_int(s)?;
        if num < 0 || num > 255 {
            return Err(CfgError { row: 0, col: 0, msg: "color channel out of range [0..255]".to_string() });
        }
        rgb[i] = num as u8;
        s.skip_blank();
        if i < 2 {
            if s.is_at_end() || s.peek() != ',' {
                return Err(CfgError { row: 0, col: 0, msg: "',' expected".to_string() });
            }
            s.advance(); // consume ','
        }
    }

    s.skip_blank();
    if !s.is_at_end() && s.peek() == ',' {
         s.advance(); // consume optional , before alpha
    }

    s.skip_blank();
    // support alpha float/int
    let alpha = if match_float(s) {
        let f = consume_float(s)?;
        (f * 255.0) as u8
    } else {
        let alpha_int = consume_int(s)?;
        if alpha_int == 1 { 255 } else { 0 }
    };

    s.skip_blank();
    if s.is_at_end() || s.peek() != ')' {
        return Err(CfgError { row: 0, col: 0, msg: "')' expected".to_string() });
    }
    s.advance(); // consume ')'

    Ok(CfgVal::Color(CfgColor { r: rgb[0], g: rgb[1], b: rgb[2], a: alpha }))
}

fn parse_number(s: &mut Scanner) -> Result<CfgVal, CfgError> {
    if match_float(s) {
        let f = consume_float(s)?;
        Ok(CfgVal::Float(f))
    } else {
        let i = consume_int(s)?;
        Ok(CfgVal::Int(i))
    }
}

fn match_float(s: &Scanner) -> bool {
    let mut s2 = Scanner::new(&s.src[s.cur..]);
    if !s2.is_at_end() && s2.peek() == '-' {
        s2.advance();
    }
    while !s2.is_at_end() && s2.peek().is_digit(10) {
        s2.advance();
    }
    !s2.is_at_end() && s2.peek() == '.'
}

fn consume_int(s: &mut Scanner) -> Result<i32, CfgError> {
    let mut sign = 1;
    if !s.is_at_end() && s.peek() == '-' {
        s.advance();
        sign = -1;
    }

    let mut num = 0;
    if s.is_at_end() || !s.peek().is_digit(10) {
        return Err(CfgError { row: 0, col: 0, msg: "digit expected".to_string() });
    }

    while !s.is_at_end() && s.peek().is_digit(10) {
        let digit = s.advance().to_digit(10).unwrap() as i32;
        num = num * 10 + digit;
    }

    Ok(sign * num)
}

fn consume_float(s: &mut Scanner) -> Result<f32, CfgError> {
    let mut sign = 1.0;
    if !s.is_at_end() && s.peek() == '-' {
        s.advance();
        sign = -1.0;
    }

    let start = s.cur;
    while !s.is_at_end() && s.peek().is_digit(10) {
        s.advance();
    }

    if s.is_at_end() || s.peek() != '.' {
         return Err(CfgError { row: 0, col: 0, msg: "float expected".to_string() });
    }
    s.advance(); // consume '.'

    while !s.is_at_end() && s.peek().is_digit(10) {
        s.advance();
    }

    let end = s.cur;
    let s_str = &s.src[start..end];
    let f : f32 = s_str.parse().unwrap_or(0.0);

    Ok(sign * f)
}

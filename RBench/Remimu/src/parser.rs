use crate::*;


fn push_token(tokens: &mut Vec<RegexToken>, t: &mut RegexToken, k_idx: &mut usize) {
    if *k_idx == 0 || tokens[*k_idx - 1].kind != t.kind || (t.kind != REMIMU_KIND_BOUND && t.kind != REMIMU_KIND_NBOUND) {
        if (t.mode & REMIMU_MODE_INVERTED) != 0 {
            for n in 0..16 {
                t.mask[n] = !t.mask[n];
            }
            t.mode &= !REMIMU_MODE_INVERTED;
        }
        tokens.push(*t);
        *k_idx += 1;
        *t = RegexToken::default();
        t.count_lo = 1;
        t.count_hi = 2;
    }
}

pub fn regex_parse(pattern: &str, tokens: &mut Vec<RegexToken>, flags: i32) -> i32 {
    let pattern_bytes = pattern.as_bytes();
    let pattern_len = pattern_bytes.len();
    let mut k: usize = 0;

    let mut state = 1; // STATE_NORMAL
    let mut esc_state = 0;
    let mut char_class_mem: i32 = -1;

    let mut token = RegexToken::default();
    token.count_lo = 1;
    token.count_hi = 2;

    let mut paren_count = 0;

    let set_mask = |t: &mut RegexToken, byte: u8| {
        let idx = (byte >> 4) as usize;
        let bit = 1 << (byte & 0xF);
        t.mask[idx] |= bit;
    };

    let set_mask_all = |t: &mut RegexToken| {
        for n in 0..16 {
            t.mask[n] = 0xFFFF;
        }
    };

    // start with an invisible group specifier layout setup multipliers !!!
    token.kind = REMIMU_KIND_OPEN;
    token.count_lo = 0;
    token.count_hi = 0;

    let mut i = 0;
    while i < pattern_len {
        let c = pattern_bytes[i];

        if state == 2 { // STATE_QUANT
            state = 3; // STATE_MODE
            if c == b'?' {
                token.count_lo = 0;
                token.count_hi = 2;
                i += 1;
                continue;
            } else if c == b'+' {
                token.count_lo = 1;
                token.count_hi = 0;
                i += 1;
                continue;
            } else if c == b'*' {
                token.count_lo = 0;
                token.count_hi = 0;
                i += 1;
                continue;
            } else if c == b'{' {
                if i + 1 >= pattern_len || pattern_bytes[i + 1] < b'0' || pattern_bytes[i + 1] > b'9' {
                    state = 1; // STATE_NORMAL
                } else {
                    i += 1;
                    let mut val: u32 = 0;
                    while i < pattern_len && pattern_bytes[i] >= b'0' && pattern_bytes[i] <= b'9' {
                        val = val * 10 + (pattern_bytes[i] - b'0') as u32;
                        if val > 0xFFFF { return -1; }
                        i += 1;
                    }
                    token.count_lo = val as u16;
                    token.count_hi = (val + 1) as u16;

                    if i < pattern_len && pattern_bytes[i] == b',' {
                        token.count_hi = 0;
                        i += 1;
                        if i < pattern_len && pattern_bytes[i] >= b'0' && pattern_bytes[i] <= b'9' {
                            let mut val2: u32 = 0;
                            while i < pattern_len && pattern_bytes[i] >= b'0' && pattern_bytes[i] <= b'9' {
                                val2 = val2 * 10 + (pattern_bytes[i] - b'0') as u32;
                                if val2 > 0xFFFF { return -1; }
                                i += 1;
                            }
                            if val2 < val { return -1; }
                            token.count_hi = (val2 + 1) as u16;
                        }
                    }

                    if i < pattern_len && pattern_bytes[i] == b'}' {
                        i += 1;
                        continue;
                    } else {
                        return -1;
                    }
                }
            }
        }

        if state == 3 { // STATE_MODE
            state = 1; // STATE_NORMAL
            if c == b'?' {
                token.mode |= REMIMU_MODE_LAZY;
                i += 1;
                continue;
            } else if c == b'+' {
                token.mode |= REMIMU_MODE_POSSESSIVE;
                i += 1;
                continue;
            }
        }

        if state == 1 { // STATE_NORMAL
            if esc_state == 1 {
                esc_state = 0;
                if c == b'n' { set_mask(&mut token, b'\n'); }
                else if c == b'r' { set_mask(&mut token, b'\r'); }
                else if c == b't' { set_mask(&mut token, b'\t'); }
                else if c == b'v' { set_mask(&mut token, b'\x0B'); }
                else if c == b'f' { set_mask(&mut token, b'\x0C'); }
                else if c == b'x' {
                    if i + 2 >= pattern_len { return -1; }
                    let mut n0 = pattern_bytes[i + 1];
                    let mut n1 = pattern_bytes[i + 2];
                    if n0 >= b'a' && n0 <= b'f' { n0 -= 0x20; }
                    if n1 >= b'a' && n1 <= b'f' { n1 -= 0x20; }
                    let mut d0 = if n0 >= b'A' && n0 <= b'F' { n0 - b'A' + 10 } else if n0 >= b'0' && n0 <= b'9' { n0 - b'0' } else { return -1; };
                    let mut d1 = if n1 >= b'A' && n1 <= b'F' { n1 - b'A' + 10 } else if n1 >= b'0' && n1 <= b'9' { n1 - b'0' } else { return -1; };
                    set_mask(&mut token, (d0 << 4) | d1);
                    i += 2;
                }
                else if [b'{', b'}', b'[', b']', b'-', b'(', b')', b'|', b'^', b'$', b'*', b'+', b'?', b':', b'.', b'/', b'\\'].contains(&c) {
                    set_mask(&mut token, c);
                    state = 2; // STATE_QUANT
                }
                else if [b'd', b's', b'w', b'D', b'S', b'W'].contains(&c) {
                    let is_upper = c <= b'Z';
                    let mut c_lower = c;
                    if is_upper { c_lower += 0x20; }

                    let mut m = [0u16; 16];
                    if c_lower == b'd' || c_lower == b'w' { m[3] |= 0x03FF; }
                    if c_lower == b's' { m[0] |= 0x3E00; m[2] |= 1; }
                    if c_lower == b'w' { m[4] |= 0xFFFE; m[5] |= 0x87FF; m[6] |= 0xFFFE; m[7] |= 0x07FF; }

                    for n in 0..16 {
                        token.mask[n] |= if is_upper { !m[n] } else { m[n] };
                    }
                    token.kind = REMIMU_KIND_NORMAL;
                    state = 2;
                }
                else if c == b'b' { token.kind = REMIMU_KIND_BOUND; state = 1; }
                else if c == b'B' { token.kind = REMIMU_KIND_NBOUND; state = 1; }
                else { return -1; }
            } else {
                push_token(tokens, &mut token, &mut k);
                if c == b'\\' {
                    esc_state = 1;
                } else if c == b'[' {
                    state = 4; // STATE_CC_INIT
                    char_class_mem = -1;
                    token.kind = REMIMU_KIND_NORMAL;
                    if i + 1 < pattern_len && pattern_bytes[i + 1] == b'^' {
                        token.mode |= REMIMU_MODE_INVERTED;
                        i += 1;
                    }
                } else if c == b'(' {
                    paren_count += 1;
                    state = 1;
                    token.kind = REMIMU_KIND_OPEN;
                    token.count_lo = 0;
                    token.count_hi = 1;
                    if i + 2 < pattern_len && pattern_bytes[i + 1] == b'?' && pattern_bytes[i + 2] == b':' {
                        token.kind = REMIMU_KIND_NCOPEN;
                        i += 2;
                    } else if i + 2 < pattern_len && pattern_bytes[i + 1] == b'?' && pattern_bytes[i + 2] == b'>' {
                        token.kind = REMIMU_KIND_NCOPEN;
                        push_token(tokens, &mut token, &mut k);
                        state = 1;
                        token.kind = REMIMU_KIND_NCOPEN;
                        token.mode = REMIMU_MODE_POSSESSIVE;
                        token.count_lo = 1;
                        token.count_hi = 2;
                        i += 2;
                    }
                } else if c == b')' {
                    paren_count -= 1;
                    if paren_count < 0 || k == 0 { return -1; }
                    token.kind = REMIMU_KIND_CLOSE;
                    state = 2; // STATE_QUANT
                    
                    let mut balance = 0;
                    let mut found: i32 = -1;
                    for l in (0..k).rev() {
                        if tokens[l].kind == REMIMU_KIND_NCOPEN || tokens[l].kind == REMIMU_KIND_OPEN {
                            if balance == 0 { found = l as i32; break; }
                            else { balance -= 1; }
                        } else if tokens[l].kind == REMIMU_KIND_CLOSE {
                            balance += 1;
                        }
                    }
                    if found == -1 { return -1; }
                    let diff = k - found as usize;
                    token.pair_offset = -(diff as i16);
                    tokens[found as usize].pair_offset = diff as i16;
                    
                    if tokens[found as usize].mode == REMIMU_MODE_POSSESSIVE {
                        push_token(tokens, &mut token, &mut k);
                        token.kind = REMIMU_KIND_CLOSE;
                        token.mode = REMIMU_MODE_POSSESSIVE;
                        token.pair_offset = -(diff as i16) - 2;
                        tokens[found as usize - 1].pair_offset = diff as i16 + 2;
                    }
                } else if c == b'.' {
                    set_mask_all(&mut token);
                    if (flags & REMIMU_FLAG_DOT_NO_NEWLINES) != 0 {
                        token.mask[1] ^= 0x04; // \n
                        token.mask[1] ^= 0x20; // \r
                    }
                    state = 2;
                } else if c == b'^' { token.kind = REMIMU_KIND_CARET; state = 1; }
                else if c == b'$' { token.kind = REMIMU_KIND_DOLLAR; state = 1; }
                else if c == b'|' { token.kind = REMIMU_KIND_OR; state = 1; }
                else {
                    set_mask(&mut token, c);
                    state = 2;
                }
            }
        } else if [4, 5, 6].contains(&state) { // STATE_CC_INIT, STATE_CC_NORMAL, STATE_CC_RANGE
            if c == b'\\' && esc_state == 0 {
                esc_state = 1;
                i += 1;
                continue;
            }
            let mut esc_c: u8 = 0;
            if esc_state == 1 {
                esc_state = 0;
                if c == b'n' { esc_c = b'\n'; }
                else if c == b'r' { esc_c = b'\r'; }
                else if c == b't' { esc_c = b'\t'; }
                else if c == b'v' { esc_c = b'\x0B'; }
                else if c == b'f' { esc_c = b'\x0C'; }
                else if c == b'x' {
                    if i + 2 >= pattern_len { return -1; }
                    let mut n0 = pattern_bytes[i + 1];
                    let mut n1 = pattern_bytes[i + 2];
                    if n0 >= b'a' && n0 <= b'f' { n0 -= 0x20; }
                    if n1 >= b'a' && n1 <= b'f' { n1 -= 0x20; }
                    let d0 = if n0 >= b'A' && n0 <= b'F' { n0 - b'A' + 10 } else if n0 >= b'0' && n0 <= b'9' { n0 - b'0' } else { return -1; };
                    let d1 = if n1 >= b'A' && n1 <= b'F' { n1 - b'A' + 10 } else if n1 >= b'0' && n1 <= b'9' { n1 - b'0' } else { return -1; };
                    esc_c = (d0 << 4) | d1;
                    i += 2;
                }
                else if [b'{', b'}', b'[', b']', b'-', b'(', b')', b'|', b'^', b'$', b'*', b'+', b'?', b':', b'.', b'/', b'\\'].contains(&c) {
                    esc_c = c;
                }
                else if [b'd', b's', b'w', b'D', b'S', b'W'].contains(&c) {
                    if state == 6 { return -1; } // CC_RANGE
                    let is_upper = c <= b'Z';
                    let mut c_lower = c;
                    if is_upper { c_lower += 0x20; }

                    let mut m = [0u16; 16];
                    if c_lower == b'd' || c_lower == b'w' { m[3] |= 0x03FF; }
                    if c_lower == b's' { m[0] |= 0x3E00; m[2] |= 1; }
                    if c_lower == b'w' { m[4] |= 0xFFFE; m[5] |= 0x87FF; m[6] |= 0xFFFE; m[7] |= 0x07FF; }

                    for n in 0..16 {
                        token.mask[n] |= if is_upper { !m[n] } else { m[n] };
                    }
                    char_class_mem = -1;
                    i += 1;
                    continue;
                }
                else { return -1; }
            }

            if state == 4 { // STATE_CC_INIT
                char_class_mem = c as i32;
                set_mask(&mut token, if esc_c != 0 { esc_c } else { c });
                state = 5; // STATE_CC_NORMAL
            }
            else if state == 5 { // STATE_CC_NORMAL
                if c == b']' && esc_c == 0 {
                    char_class_mem = -1;
                    state = 2; // STATE_QUANT
                    i += 1;
                    continue;
                }
                else if c == b'-' && esc_c == 0 && char_class_mem >= 0 {
                    state = 6; // STATE_CC_RANGE
                    i += 1;
                    continue;
                }
                else {
                    let active_c = if esc_c != 0 { esc_c } else { c };
                    char_class_mem = active_c as i32;
                    set_mask(&mut token, active_c);
                }
            }
            else if state == 6 { // STATE_CC_RANGE
                if c == b']' && esc_c == 0 {
                    char_class_mem = -1;
                    set_mask(&mut token, b'-');
                    state = 2; // STATE_QUANT
                    i += 1;
                    continue;
                }
                else {
                    if char_class_mem == -1 { return -1; }
                    let active_c = if esc_c != 0 { esc_c } else { c };
                    if active_c < char_class_mem as u8 { return -1; }
                    for j in (char_class_mem as u8)..=active_c {
                        set_mask(&mut token, j);
                    }
                    state = 5; // STATE_CC_NORMAL
                    char_class_mem = -1;
                }
            }
        }

        i += 1;
    }

    // Wrap-up phase ... solvers structure layout setup multipliers !!!
    push_token(tokens, &mut token, &mut k);
    token.kind = REMIMU_KIND_CLOSE;
    token.count_lo = 1; token.count_hi = 2;
    push_token(tokens, &mut token, &mut k);
    token.kind = REMIMU_KIND_END;
    push_token(tokens, &mut token, &mut k);

    tokens[0].pair_offset = (k - 2) as i16;
    tokens[k - 2].pair_offset = -((k - 2) as i16);

    // Copy quantifiers logic drivers setup setup solvers !!!
    let mut n = 0;
    for k2 in 0..k {
        if tokens[k2].kind == REMIMU_KIND_CLOSE {
            tokens[k2].mask[0] = n; n += 1;
            let k3 = (k2 as i16 + tokens[k2].pair_offset) as usize;
            tokens[k3].count_lo = tokens[k2].count_lo;
            tokens[k3].count_hi = tokens[k2].count_hi;
            tokens[k3].mask[0] = n; n += 1;
            tokens[k3].mode = tokens[k2].mode;
        } else if [REMIMU_KIND_OR, REMIMU_KIND_OPEN, REMIMU_KIND_NCOPEN].contains(&tokens[k2].kind) {
            let mut balance = 0;
            let mut found: i32 = -1;
            for l in (k2+1)..k {
                if tokens[l].kind == REMIMU_KIND_OR && balance == 0 { found = l as i32; break; }
                else if tokens[l].kind == REMIMU_KIND_CLOSE {
                    if balance == 0 { found = l as i32; break; }
                    else { balance -= 1; }
                } else if [REMIMU_KIND_NCOPEN, REMIMU_KIND_OPEN].contains(&tokens[l].kind) { balance += 1; }
            }
            if found != -1 {
                let diff = found as usize - k2;
                if tokens[k2].kind == REMIMU_KIND_OR { tokens[k2].pair_offset = diff as i16; }
                else { tokens[k2].mask[15] = diff as u16; }
            }
        }
    }

    k as i32
}

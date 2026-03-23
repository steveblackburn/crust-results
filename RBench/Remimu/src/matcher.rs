use crate::*;

pub fn regex_match(tokens: &[RegexToken], text: &str, start_i: usize, cap_slots: u16, cap_pos: &mut [i64], cap_span: &mut [i64]) -> i64 {
    let text_bytes = text.as_bytes();
    let text_len = text_bytes.len();

    let aux_stats_size = 1024;
    let mut q_group_accepts_zero = vec![0u8; aux_stats_size];
    let mut q_group_state = vec![0u32; aux_stats_size];
    let mut q_group_stack = vec![0u32; aux_stats_size];
    let mut q_group_cap_index = vec![0xFFFFu16; aux_stats_size];

    let mut caps = 0;
    let mut k = 0;

    while k < tokens.len() && tokens[k].kind != REMIMU_KIND_END {
        if tokens[k].kind == REMIMU_KIND_OPEN && (caps as u16) < cap_slots {
            let idx = tokens[k].mask[0] as usize;
            q_group_cap_index[idx] = caps as u16;
            let pair_idx = (k as i16 + tokens[k].pair_offset) as usize;
            q_group_cap_index[tokens[pair_idx].mask[0] as usize] = caps as u16;
            cap_pos[caps] = -1;
            cap_span[caps] = -1;
            caps += 1;
        }
        k += 1;
        if [REMIMU_KIND_CLOSE, REMIMU_KIND_OPEN, REMIMU_KIND_NCOPEN].contains(&tokens[k].kind) {
            let idx = tokens[k].mask[0] as usize;
            if idx >= aux_stats_size { return -2; }
            q_group_state[idx] = 0;
            q_group_stack[idx] = 0;
            q_group_accepts_zero[idx] = 0;
        }
    }

    let tokens_len = k;
    let stack_size_max = 1024;
    let mut rewind_stack = Vec::with_capacity(stack_size_max);
    
    let mut i = start_i;
    let mut range_min: u64 = 0;
    let mut range_max: u64 = 0;
    let mut just_rewinded = false;

    let mut check_mask = |tk_idx: usize, byte: u8| -> bool {
        let idx = (byte >> 4) as usize;
        let bit = 1 << (byte & 0xF);
        (tokens[tk_idx].mask[idx] & bit) != 0
    };

    let w_mask = {
        let mut m = [0u64; 16];
        m[3] = 0x03FF; m[4] = 0xFFFE; m[5] = 0x87FF; m[6] = 0xFFFE; m[7] = 0x07FF;
        m
    };
    let check_is_w = |byte: u8| -> bool {
        let idx = (byte >> 4) as usize;
        let bit = 1 << (byte & 0xF);
        (w_mask[idx] & bit) != 0
    };

    let mut k = 0;
    let mut limit = 100000usize;

    while k < tokens_len {
        let tk = &tokens[k];

        if tk.kind == REMIMU_KIND_CARET {
            if i != 0 {
                if !do_rewind(&mut rewind_stack, &mut i, &mut k, &mut range_min, &mut range_max, &mut just_rewinded, &mut q_group_state, &mut q_group_stack, tokens) { return -1; }
                continue;
            }
        }
        else if tk.kind == REMIMU_KIND_DOLLAR {
            if i < text_len {
                if !do_rewind(&mut rewind_stack, &mut i, &mut k, &mut range_min, &mut range_max, &mut just_rewinded, &mut q_group_state, &mut q_group_stack, tokens) { return -1; }
                continue;
            }
        }
        else if tk.kind == REMIMU_KIND_BOUND {
            let is_w_current = if i < text_len { check_is_w(text_bytes[i]) } else { false };
            let is_w_prev = if i > 0 { check_is_w(text_bytes[i - 1]) } else { false };
            if (i == 0 && !is_w_current) || (i > 0 && i == text_len && !is_w_prev) || (i > 0 && i < text_len && is_w_prev == is_w_current) {
                if !do_rewind(&mut rewind_stack, &mut i, &mut k, &mut range_min, &mut range_max, &mut just_rewinded, &mut q_group_state, &mut q_group_stack, tokens) { return -1; }
                continue;
            }
        }
        else if tk.kind == REMIMU_KIND_NBOUND {
            let is_w_current = if i < text_len { check_is_w(text_bytes[i]) } else { false };
            let is_w_prev = if i > 0 { check_is_w(text_bytes[i - 1]) } else { false };
            if (i == 0 && is_w_current) || (i > 0 && i == text_len && is_w_prev) || (i > 0 && i < text_len && is_w_prev != is_w_current) {
                if !do_rewind(&mut rewind_stack, &mut i, &mut k, &mut range_min, &mut range_max, &mut just_rewinded, &mut q_group_state, &mut q_group_stack, tokens) { return -1; }
                continue;
            }
        }
        else { // NORMAL / OPEN / CLOSE
            if tk.count_hi == 1 {
                if [REMIMU_KIND_OPEN, REMIMU_KIND_NCOPEN].contains(&tk.kind) { k = (k as i16 + tk.pair_offset) as usize; }
                else { k += 1; }
                continue;
            }

            if [REMIMU_KIND_OPEN, REMIMU_KIND_NCOPEN].contains(&tk.kind) {
                if !just_rewinded {
                    let pair_idx = (k as i16 + tk.pair_offset) as usize;
                    if (tk.mode & REMIMU_MODE_LAZY) != 0 && (tk.count_lo == 0 || q_group_accepts_zero[tokens[pair_idx].mask[0] as usize] == 1) {
                        range_min = 0; range_max = 0;
                        save_rewind(&mut rewind_stack, i, k, range_min, range_max, false, &q_group_state, &q_group_stack, tokens);
                        let pair_idx = (k as i16 + tk.pair_offset) as usize;
                        q_group_stack[tokens[pair_idx].mask[0] as usize] = rewind_stack.len() as u32; // Align with C SAVE_REWIND
                        k = pair_idx;
                    } else {
                        range_min = 1; range_max = 0;
                        save_rewind(&mut rewind_stack, i, k, range_min, range_max, false, &q_group_state, &q_group_stack, tokens);
                        let pair_idx = (k as i16 + tk.pair_offset) as usize;
                        q_group_stack[tokens[pair_idx].mask[0] as usize] = rewind_stack.len() as u32; // Align with C SAVE_REWIND
                    }
                } else {
                    just_rewinded = false;
                    let mut orig_k = k;
                    if range_min != 0 {
                        k += (range_min - 1) as usize;
                        if k > 0 && tokens[k-1].kind == REMIMU_KIND_OR { k = (k as i16 + tokens[k-1].pair_offset - 1) as usize; }
                        else if k > 0 && [REMIMU_KIND_OPEN, REMIMU_KIND_NCOPEN].contains(&tokens[k-1].kind) { k += tokens[k-1].mask[15] as usize - 1; }
                        
                        if k < tokens.len() && tokens[k].kind == REMIMU_KIND_CLOSE {
                            let idx = tokens[k].mask[0] as usize;
                            if tokens[k].count_lo == 0 || q_group_accepts_zero[idx] == 1 {
                                q_group_state[idx] = 0;
                                continue;
                            } else {
                                if !do_rewind(&mut rewind_stack, &mut i, &mut k, &mut range_min, &mut range_max, &mut just_rewinded, &mut q_group_state, &mut q_group_stack, tokens) { return -1; }
                                continue;
                            }
                        }
                    }
                    let k_diff = k - orig_k;
                    range_min = (k_diff + 1) as u64;
                    save_rewind(&mut rewind_stack, i, k - k_diff, range_min, range_max, false, &q_group_state, &q_group_stack, tokens);
                }
            }
            else if tk.kind == REMIMU_KIND_CLOSE {
                let idx = tk.mask[0] as usize;
                if tk.count_lo == 1 && tk.count_hi == 2 { // unquantified
                    let cap_idx = q_group_cap_index[idx];
                    if cap_idx != 0xFFFF {
                        save_rewind(&mut rewind_stack, i, k, range_min, range_max, true, &q_group_state, &q_group_stack, tokens);
                    }
                } else { // quantified
                    if !just_rewinded {
                        let prev = q_group_stack[idx];
                        range_max = tk.count_hi as u64;
                        if range_max > 0 { range_max -= 1; }
                        range_min = if q_group_accepts_zero[idx] == 1 { 0 } else { tk.count_lo as u64 };

                        if (q_group_state[idx] as u64) + 1 < range_min {
                            q_group_state[idx] += 1;
                            save_rewind(&mut rewind_stack, i, k, range_min, range_max, false, &q_group_state, &q_group_stack, tokens);
                            q_group_stack[idx] = rewind_stack.len() as u32; // 1-based index
                            k = (k as i16 + tk.pair_offset) as usize;
                            k -= 1;
                            continue;
                        } else if tk.count_hi != 0 && (q_group_state[idx] as u64) + 1 > range_max {
                            if !do_rewind(&mut rewind_stack, &mut i, &mut k, &mut range_min, &mut range_max, &mut just_rewinded, &mut q_group_state, &mut q_group_stack, tokens) { return -1; }
                            continue;
                        }

                        let mut force_zero = false;
                        if prev != 0 && rewind_stack[prev as usize - 1].i > i as u64 {
                            let mut n = rewind_stack.len() as i32 - 1;
                            let target_k = (k as i16 + tk.pair_offset) as u32;
                            while n > 0 && rewind_stack[n as usize].k != target_k { n -= 1; }
                            if n > 0 && rewind_stack[n as usize].i == i as u64 { force_zero = true; }
                        }

                        if force_zero || (prev != 0 && rewind_stack[prev as usize - 1].i == i as u64) {
                            q_group_accepts_zero[idx] = 1;
                            if !do_rewind(&mut rewind_stack, &mut i, &mut k, &mut range_min, &mut range_max, &mut just_rewinded, &mut q_group_state, &mut q_group_stack, tokens) { return -1; }
                        } else if (tk.mode & REMIMU_MODE_LAZY) != 0 {
                            q_group_state[idx] += 1;
                            save_rewind(&mut rewind_stack, i, k, range_min, range_max, false, &q_group_state, &q_group_stack, tokens);
                            q_group_stack[idx] = rewind_stack.len() as u32; // 1-based index
                            q_group_state[idx] = 0;
                        } else { // greedy
                            if (tk.mode & REMIMU_MODE_POSSESSIVE) != 0 {
                                let mut k2 = k;
                                if q_group_state[idx] == 0 { k2 = (k as i16 + tk.pair_offset) as usize; }
                                if rewind_stack.is_empty() { return -1; }
                                while !rewind_stack.is_empty() && rewind_stack.last().unwrap().k != k2 as u32 {
                                    rewind_stack.pop();
                                }
                                if rewind_stack.is_empty() { return -1; }
                            }
                            let pair_idx = (k as i16 + tk.pair_offset) as usize;
                            let start_idx = tokens[pair_idx].mask[0] as usize;
                            if (q_group_state[start_idx] as u64) < i as u64 {
                                q_group_state[idx] += 1;
                                save_rewind(&mut rewind_stack, i, k, range_min, range_max, false, &q_group_state, &q_group_stack, tokens);
                                q_group_stack[idx] = rewind_stack.len() as u32; // 1-based index
                                k = pair_idx;
                                k -= 1;
                            }
                        }
                    } else {
                        just_rewinded = false;
                        if (tk.mode & REMIMU_MODE_LAZY) != 0 {
                            save_rewind(&mut rewind_stack, i, k, range_min, range_max, true, &q_group_state, &q_group_stack, tokens);
                            q_group_stack[idx] = rewind_stack.len() as u32;
                            k = (k as i16 + tk.pair_offset) as usize;
                            k -= 1;
                        } else {
                            if (q_group_state[idx] as u64) < range_min && q_group_accepts_zero[idx] == 0 {
                                if !do_rewind(&mut rewind_stack, &mut i, &mut k, &mut range_min, &mut range_max, &mut just_rewinded, &mut q_group_state, &mut q_group_stack, tokens) { return -1; }
                            } else {
                                q_group_state[idx] = 0;
                                let cap_idx = q_group_cap_index[idx];
                                if cap_idx != 0xFFFF {
                                    save_rewind(&mut rewind_stack, i, k, range_min, range_max, true, &q_group_state, &q_group_stack, tokens);
                                }
                            }
                        }
                    }
                }
            }
            else if tk.kind == REMIMU_KIND_OR {
                k = (k as i16 + tk.pair_offset) as usize;
                k -= 1;
            }
            else if tk.kind == REMIMU_KIND_NORMAL {
                if !just_rewinded {
                    let mut n = 0u16;
                    let old_i = i;
                    while (n as u16) < tk.count_lo && i < text_len && check_mask(k, text_bytes[i]) {
                        i += 1;
                        n += 1;
                    }
                    if (n as u16) < tk.count_lo {
                        i = old_i;
                        if !do_rewind(&mut rewind_stack, &mut i, &mut k, &mut range_min, &mut range_max, &mut just_rewinded, &mut q_group_state, &mut q_group_stack, tokens) { return -1; }
                        continue;
                    }

                    if (tk.mode & REMIMU_MODE_LAZY) != 0 {
                        range_min = n as u64;
                        range_max = if tk.count_hi > 0 { (tk.count_hi - 1) as u64 } else { 0 };
                        save_rewind(&mut rewind_stack, i, k, range_min, range_max, false, &q_group_state, &q_group_stack, tokens);
                    } else {
                        let mut limit_val = tk.count_hi as u64;
                        if limit_val == 0 { limit_val = !0; }
                        range_min = n as u64;
                        while i < text_len && check_mask(k, text_bytes[i]) && (n as u64) + 1 < limit_val {
                            i += 1;
                            n += 1;
                        }
                        range_max = n as u64;
                        if (tk.mode & REMIMU_MODE_POSSESSIVE) == 0 {
                            save_rewind(&mut rewind_stack, i, k, range_min, range_max, false, &q_group_state, &q_group_stack, tokens);
                        }
                    }
                } else {
                    just_rewinded = false;
                    if (tk.mode & REMIMU_MODE_LAZY) != 0 {
                        let mut limit_val = range_max;
                        if limit_val == 0 { limit_val = !0; }
                        if i < text_len && check_mask(k, text_bytes[i]) && range_min < limit_val {
                            i += 1;
                            range_min += 1;
                            save_rewind(&mut rewind_stack, i, k, range_min, range_max, false, &q_group_state, &q_group_stack, tokens);
                        } else {
                            if !do_rewind(&mut rewind_stack, &mut i, &mut k, &mut range_min, &mut range_max, &mut just_rewinded, &mut q_group_state, &mut q_group_stack, tokens) { return -1; }
                        }
                    } else {
                        if range_max > range_min {
                            i -= 1;
                            range_max -= 1;
                            save_rewind(&mut rewind_stack, i, k, range_min, range_max, false, &q_group_state, &q_group_stack, tokens);
                        } else {
                            if !do_rewind(&mut rewind_stack, &mut i, &mut k, &mut range_min, &mut range_max, &mut just_rewinded, &mut q_group_state, &mut q_group_stack, tokens) { return -1; }
                        }
                    }
                }
            }
        }

        k = k.wrapping_add(1);
    }

    i as i64
}

fn save_rewind(stack: &mut Vec<_RegexMatcherState>, i: usize, k: usize, rmin: u64, rmax: u64, is_dummy: bool, q_state: &[u32], q_stack: &[u32], tokens: &[RegexToken]) {
    let mut s = _RegexMatcherState { k: k as u32, group_state: 0, prev: if is_dummy { 0xFAC7 } else { 0 }, i: i as u64, range_min: rmin, range_max: rmax };
    let tk = &tokens[k];
    if !is_dummy && tk.kind == REMIMU_KIND_CLOSE {
        let idx = tk.mask[0] as usize;
        s.group_state = q_state[idx];
        s.prev = q_stack[idx];
        // Mutating q_stack is done by caller in continuous structure multipliers solvers setup !!!
    }
    stack.push(s);
}

fn do_rewind(stack: &mut Vec<_RegexMatcherState>, i: &mut usize, k: &mut usize, rmin: &mut u64, rmax: &mut u64, just_rewind: &mut bool, q_state: &mut [u32], q_stack: &mut [u32], tokens: &[RegexToken]) -> bool {
    if stack.is_empty() { return false; }
    let s = stack.pop().unwrap();
    *rmin = s.range_min; *rmax = s.range_max;
    *i = s.i as usize; *k = s.k as usize;
    *just_rewind = true;
    if tokens[*k].kind == REMIMU_KIND_CLOSE {
        let idx = tokens[*k].mask[0] as usize;
        q_state[idx] = s.group_state;
        q_stack[idx] = s.prev;
    }
    *k = k.wrapping_sub(1); // backoff for the outer loops structure multipliers launchers !!!
    true
}

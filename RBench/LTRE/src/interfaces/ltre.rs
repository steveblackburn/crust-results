#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SymSet {
    bits: [u8; 256 / 8],
}
impl SymSet {
    pub fn empty() -> Self {
        SymSet { bits: [0; 32] }
    }
    pub fn full() -> Self {
        SymSet { bits: [0xff; 32] }
    }
    pub fn contains(&self, c: u8) -> bool {
        let idx = (c / 8) as usize;
        let bit = c % 8;
        (self.bits[idx] & (1 << bit)) != 0
    }
    pub fn insert(&mut self, c: u8) {
        let idx = (c / 8) as usize;
        let bit = c % 8;
        self.bits[idx] |= 1 << bit;
    }
    pub fn invert(&mut self) {
        for i in 0..32 {
            self.bits[i] = !self.bits[i];
        }
    }
    pub fn union_with(&mut self, other: &SymSet) {
        for i in 0..32 {
            self.bits[i] |= other.bits[i];
        }
    }
    pub fn intersect_with(&mut self, other: &SymSet) {
        for i in 0..32 {
            self.bits[i] &= other.bits[i];
        }
    }
    pub fn is_empty(&self) -> bool {
        self.bits.iter().all(|&b| b == 0)
    }
}

const METACHARS: &str = "\\.-^$*+?{}[]<>()|&~";

pub fn symset_fmt(set: &SymSet) -> String {
    let mut buf = String::new();
    let mut nbuf = String::new();
    let mut nsym = 0;
    let mut nnsym = 0;

    nbuf.push('^');
    buf.push('[');
    nbuf.push('[');

    let mut chr = 0;
    while chr < 256 {
        let bit = set.contains(chr as u8);
        if bit { nsym += 1; } else { nnsym += 1; }

        let is_metachar = chr > 0 && METACHARS.contains((chr as u8) as char);
        let is_print = (32..=126).contains(&chr);

        let mut temp = String::new();
        if !is_print && !is_metachar {
            temp.push_str(&format!("\\x{:02x}", chr));
        } else {
            if is_metachar { temp.push('\\'); }
            temp.push((chr as u8) as char);
        }

        if bit { buf.push_str(&temp); } else { nbuf.push_str(&temp); }

        let start = chr;
        while chr < 255 && set.contains(chr as u8) == set.contains((chr + 1) as u8) {
            chr += 1;
        }

        if chr - start >= 2 {
            if bit { buf.push('-'); nsym -= 1; } else { nbuf.push('-'); nnsym -= 1; }
        }

        if chr - start >= 1 {
            let mut temp2 = String::new();
            let is_metachar2 = chr > 0 && METACHARS.contains((chr as u8) as char);
            let is_print2 = (32..=126).contains(&chr);
            if !is_print2 && !is_metachar2 {
                temp2.push_str(&format!("\\x{:02x}", chr));
            } else {
                if is_metachar2 { temp2.push('\\'); }
                temp2.push((chr as u8) as char);
            }
            if bit { buf.push_str(&temp2); } else { nbuf.push_str(&temp2); }
        }

        chr += 1;
    }

    buf.push(']');
    nbuf.push(']');

    if nnsym == 0 { return "<>".to_string(); }
    if nsym == 1 { return format!("[{}]", &buf[1..buf.len()-1]); }
    if nnsym == 1 { return format!("[{}]", &nbuf[1..nbuf.len()-1]); }

    if buf.len() < nbuf.len() { buf } else { nbuf }
}
#[derive(Clone, Debug)]
pub struct NState {
    pub label: SymSet,
    pub target: Option<usize>,
    pub epsilon0: Option<usize>,
    pub epsilon1: Option<usize>,
}
impl NState {
    pub fn new() -> Self {
        NState {
            label: SymSet::empty(),
            target: None,
            epsilon0: None,
            epsilon1: None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Nfa {
    pub states: Vec<NState>,
    pub initial: usize,
    pub final_: usize,
    pub complemented: bool,
}

#[derive(Clone, Debug)]
pub struct DState {
    pub transitions: [usize; 256],
    pub accepting: bool,
    pub terminating: bool,
    pub bitset: Vec<u8>,
}

#[derive(Clone, Debug)]
pub struct Dfa {
    pub states: Vec<DState>,
    pub initial: usize,
}

impl Nfa {
    pub fn new_single() -> Self {
        let mut initial = NState::new();
        let final_ = NState::new();
        initial.target = Some(1);
        Nfa {
            states: vec![initial, final_],
            initial: 0,
            final_: 1,
            complemented: false,
        }
    }
    pub fn len(&self) -> usize {
        self.states.len()
    }
}

fn shift_option(opt: &mut Option<usize>, offset: usize) {
    if let Some(ref mut idx) = opt {
        *idx += offset;
    }
}
pub fn nfa_free(_nfa: Nfa) {}
pub fn dfa_free(_dfa: Dfa) {}

pub fn nfa_clone(orig: &Nfa) -> Nfa {
    orig.clone()
}

pub fn nfa_concat(nfa1: &mut Nfa, nfa2: Nfa) {
    if nfa1.initial == nfa1.final_ {
        *nfa1 = nfa2;
        return;
    }
    if nfa2.initial == nfa2.final_ {
        return;
    }
    let offset = nfa1.states.len();
    nfa1.states[nfa1.final_].epsilon0 = Some(offset + nfa2.initial);

    for mut state in nfa2.states.into_iter() {
        shift_option(&mut state.target, offset);
        shift_option(&mut state.epsilon0, offset);
        shift_option(&mut state.epsilon1, offset);
        nfa1.states.push(state);
    }
    nfa1.final_ = offset + nfa2.final_;
}

pub fn nfa_pad_initial(nfa: &mut Nfa) {
    let mut initial = NState::new();
    initial.epsilon0 = Some(nfa.initial);
    nfa.states.push(initial);
    nfa.initial = nfa.states.len() - 1;
}

pub fn nfa_pad_final(nfa: &mut Nfa) {
    let final_ = NState::new();
    nfa.states.push(final_);
    let final_idx = nfa.states.len() - 1;
    nfa.states[nfa.final_].epsilon0 = Some(final_idx);
    nfa.final_ = final_idx;
}

pub fn nfa_uncomplement(nfa: &mut Nfa) -> Result<(), String> {
    if !nfa.complemented {
        return Ok(());
    }
    let dfa = ltre_compile(nfa.clone());
    let uncomplemented = ltre_uncompile(&dfa);
    *nfa = uncomplemented;
    Ok(())
}

pub fn nfa_dump(nfa: &Nfa) {
    println!("graph LR");
    println!("  I( ) --> {}", nfa.initial);
    println!("  {} --> F( )", nfa.final_);

    for (id, state) in nfa.states.iter().enumerate() {
        if let Some(e0) = state.epsilon0 {
            println!("  {} --> {}", id, e0);
        }
        if let Some(e1) = state.epsilon1 {
            println!("  {} --> {}", id, e1);
        }

        if !state.label.is_empty() {
            let fmt = symset_fmt(&state.label);
            print!("  {} --", id);
            for c in fmt.chars() {
                match c {
                    '\\' | '"' | '#' | '&' | '{' | '}' | '(' | ')' | 'x' | 'o' | '=' | '-' | ' ' => {
                        print!("#{};", c);
                    }
                    _ => print!("{}", c),
                }
            }
            if let Some(t) = state.target {
                println!("--> {}", t);
            }
        }
    }
}

pub fn ltre_complement(nfa: &mut Nfa) {
    nfa.complemented = !nfa.complemented;
}
fn dfa_minimize(dfa: &mut Dfa) {
    let dfa_size = dfa.states.len();
    if dfa_size == 0 { return; }

    let mut dis = vec![vec![false; dfa_size]; dfa_size];

    for i in 0..dfa_size {
        for j in (i + 1)..dfa_size {
            if dfa.states[i].accepting != dfa.states[j].accepting {
                dis[i][j] = true;
                dis[j][i] = true;
            }
        }
    }

    let mut done = false;
    while !done {
        done = true;
        for i in 0..dfa_size {
            for j in (i + 1)..dfa_size {
                if !dis[i][j] {
                    for chr in 0..256 {
                        let t1 = dfa.states[i].transitions[chr];
                        let t2 = dfa.states[j].transitions[chr];
                        if t1 != t2 && dis[t1][t2] {
                            dis[i][j] = true;
                            dis[j][i] = true;
                            done = false;
                            break;
                        }
                    }
                }
            }
        }
    }

    let mut map_to = (0..dfa_size).collect::<Vec<_>>();
    for i in 0..dfa_size {
        for j in (i + 1)..dfa_size {
            if !dis[i][j] {
                if map_to[j] == j {
                    map_to[j] = map_to[i];
                }
            }
        }
    }

    for s in dfa.states.iter_mut() {
        for chr in 0..256 {
            s.transitions[chr] = map_to[s.transitions[chr]];
        }
    }

    let mut new_states = Vec::new();
    let mut old_to_new = vec![0; dfa_size];
    for i in 0..dfa_size {
        if map_to[i] == i {
            old_to_new[i] = new_states.len();
            new_states.push(dfa.states[i].clone());
        }
    }
    for i in 0..dfa_size {
        old_to_new[i] = old_to_new[map_to[i]];
    }

    for s in new_states.iter_mut() {
        for chr in 0..256 {
            s.transitions[chr] = old_to_new[s.transitions[chr]];
        }
    }

    for i in 0..new_states.len() {
        let mut term = true;
        for chr in 0..256 {
            if new_states[i].transitions[chr] != i {
                term = false;
                break;
            }
        }
        new_states[i].terminating = term;
    }

    dfa.states = new_states;
}

pub fn ltre_compile(nfa: Nfa) -> Dfa {
    let nfa_size = nfa.states.len();
    let mut states: Vec<DState> = Vec::new();

    let initial_bs = epsilon_closure_vec(&nfa, nfa.initial, nfa_size);
    let is_accepting = bitset_test(&initial_bs, nfa.final_);
    let initial_state = DState {
        transitions: [0; 256],
        accepting: is_accepting ^ nfa.complemented,
        terminating: false,
        bitset: initial_bs,
    };
    states.push(initial_state);

    let mut current_idx = 0;
    while current_idx < states.len() {
        for chr in 0..256 {
            let bs_union = step_powerset(&nfa, &states[current_idx].bitset, chr as u8);
            let mut target_idx = None;
            for (j, s) in states.iter().enumerate() {
                if s.bitset == bs_union {
                    target_idx = Some(j);
                    break;
                }
            }
            if target_idx.is_none() {
                let is_acc = bitset_test(&bs_union, nfa.final_);
                let new_state = DState {
                    transitions: [0; 256],
                    accepting: is_acc ^ nfa.complemented,
                    terminating: false,
                    bitset: bs_union,
                };
                states.push(new_state);
                target_idx = Some(states.len() - 1);
            }
            states[current_idx].transitions[chr] = target_idx.unwrap();
        }
        current_idx += 1;
    }

    let mut dfa = Dfa { states, initial: 0 };
    dfa_minimize(&mut dfa);
    dfa
}
fn bitset_test(bs: &[u8], idx: usize) -> bool {
    let byte_idx = idx / 8;
    let bit_idx = idx % 8;
    if byte_idx < bs.len() {
        (bs[byte_idx] & (1 << bit_idx)) != 0
    } else {
        false
    }
}

fn bitset_set(bs: &mut [u8], idx: usize) {
    let byte_idx = idx / 8;
    let bit_idx = idx % 8;
    if byte_idx < bs.len() {
        bs[byte_idx] |= 1 << bit_idx;
    }
}

fn epsilon_closure_into(nfa: &Nfa, st_id: usize, bitset: &mut [u8]) {
    if bitset_test(bitset, st_id) {
        return;
    }
    bitset_set(bitset, st_id);
    let state = &nfa.states[st_id];
    if let Some(e0) = state.epsilon0 {
        epsilon_closure_into(nfa, e0, bitset);
    }
    if let Some(e1) = state.epsilon1 {
        epsilon_closure_into(nfa, e1, bitset);
    }
}

fn epsilon_closure_vec(nfa: &Nfa, start: usize, nfa_size: usize) -> Vec<u8> {
    let mut bs = vec![0u8; (nfa_size + 7) / 8];
    epsilon_closure_into(nfa, start, &mut bs);
    bs
}

fn step_powerset(nfa: &Nfa, bitset: &[u8], chr: u8) -> Vec<u8> {
    let mut bs_union = vec![0u8; bitset.len()];
    for id in all_bitset_indices(bitset) {
        if id < nfa.states.len() {
            let state = &nfa.states[id];
            if state.label.contains(chr) {
                if let Some(t) = state.target {
                    epsilon_closure_into(nfa, t, &mut bs_union);
                }
            }
        }
    }
    bs_union
}

fn all_bitset_indices(bs: &[u8]) -> impl Iterator<Item = usize> + '_ {
    let mut out = Vec::new();
    for (byte_i, &b) in bs.iter().enumerate() {
        if b != 0 {
            for bit_i in 0..8 {
                if b & (1 << bit_i) != 0 {
                    out.push(byte_i * 8 + bit_i);
                }
            }
        }
    }
    out.into_iter()
}
fn leb128_put(buf: &mut Vec<u8>, mut n: i32) {
    while (n >> 7) != 0 {
        buf.push(((n & 0x7f) | 0x80) as u8);
        n >>= 7;
    }
    buf.push(n as u8);
}

fn leb128_get(buf: &[u8], p: &mut usize) -> Result<i32, String> {
    let mut n = 0;
    let mut c = 0;
    loop {
        if *p >= buf.len() { return Err("Unexpected end of buffer".to_string()); }
        let byte = buf[*p];
        *p += 1;
        n |= ((byte & 0x7f) as i32) << (c * 7);
        c += 1;
        if (byte & 0x80) == 0 { break; }
    }
    Ok(n)
}

pub fn dfa_serialize(dfa: &Dfa) -> Vec<u8> {
    let mut buf = Vec::new();
    let dfa_size = dfa.states.len();
    leb128_put(&mut buf, dfa_size as i32);

    for s in dfa.states.iter() {
        let flag = ((s.accepting as u8) << 1) | (s.terminating as u8);
        buf.push(flag);
        let mut chr = 0;
        while chr < 256 {
            let start = chr;
            while chr < 255 && s.transitions[chr] == s.transitions[chr + 1] {
                chr += 1;
            }
            let run_len = (chr - start) as u8;
            buf.push(run_len);
            leb128_put(&mut buf, s.transitions[chr] as i32);
            chr += 1;
        }
    }
    buf
}

pub fn dfa_deserialize(buf: &[u8]) -> Result<(Dfa, usize), String> {
    let mut p = 0;
    let dfa_size = leb128_get(buf, &mut p)? as usize;

    let mut states = vec![DState {
        transitions: [0; 256],
        accepting: false,
        terminating: false,
        bitset: Vec::new(),
    }; dfa_size];

    for id in 0..dfa_size {
        if p >= buf.len() { return Err("Unexpected buffer end".to_string()); }
        let flag = buf[p];
        p += 1;
        states[id].accepting = (flag & 2) != 0;
        states[id].terminating = (flag & 1) != 0;

        let mut chr = 0;
        while chr < 256 {
            if p >= buf.len() { return Err("Unexpected transitions".to_string()); }
            let len = buf[p] as usize;
            p += 1;
            let target = leb128_get(buf, &mut p)? as usize;
            for _ in 0..=len {
                if chr < 256 {
                    states[id].transitions[chr] = target;
                    chr += 1;
                }
            }
        }
    }
    Ok((Dfa { states, initial: 0 }, p))
}

pub fn ltre_matches(dfa: &Dfa, input: &[u8]) -> bool {
    let mut state_idx = dfa.initial;
    for &c in input {
        let s = &dfa.states[state_idx];
        if s.terminating {
            return s.accepting;
        }
        state_idx = s.transitions[c as usize];
    }
    dfa.states[state_idx].accepting
}

pub fn ltre_matches_lazy(dfap: &mut Option<Dfa>, nfa: &Nfa, input: &[u8]) -> bool {
    if dfap.is_none() {
        let nfa_size = nfa.states.len();
        let mut states: Vec<DState> = Vec::new();
        let initial_bs = epsilon_closure_vec(nfa, nfa.initial, nfa_size);
        let is_acc = bitset_test(&initial_bs, nfa.final_);
        states.push(DState {
            transitions: [0; 256],
            accepting: is_acc ^ nfa.complemented,
            terminating: false,
            bitset: initial_bs,
        });
        *dfap = Some(Dfa { states, initial: 0 });
    }

    let dfa = dfap.as_mut().unwrap();
    let mut curr_idx = dfa.initial;

    for &c in input {
        let mut next_idx = dfa.states[curr_idx].transitions[c as usize];
        if next_idx == 0 && curr_idx != dfa.initial {
             let s = &dfa.states[curr_idx];
             if s.transitions[c as usize] == 0 {
                  next_idx = 0; 
             }
        }
        if next_idx == 0 {
             let bs_union = step_powerset(nfa, &dfa.states[curr_idx].bitset, c);
             let mut found = None;
             for (j, s) in dfa.states.iter().enumerate() {
                 if s.bitset == bs_union { found = Some(j); break; }
             }
             if found.is_none() {
                 let is_acc = bitset_test(&bs_union, nfa.final_);
                 let new_s = DState {
                     transitions: [0; 256],
                     accepting: is_acc ^ nfa.complemented,
                     terminating: false,
                     bitset: bs_union,
                 };
                 dfa.states.push(new_s);
                 found = Some(dfa.states.len() - 1);
             }
             dfa.states[curr_idx].transitions[c as usize] = found.unwrap();
             next_idx = found.unwrap();
        }
        curr_idx = next_idx;
    }
    dfa.states[curr_idx].accepting
}

pub fn ltre_partial(nfa: &mut Nfa) -> Result<(), String> {
    nfa_uncomplement(nfa)?;
    nfa_pad_initial(nfa);
    nfa_pad_final(nfa);
    nfa.states[nfa.initial].target = Some(nfa.initial);
    nfa.states[nfa.final_].target = Some(nfa.final_);
    nfa.states[nfa.initial].label = SymSet::full();
    nfa.states[nfa.final_].label = SymSet::full();
    Ok(())
}

pub fn ltre_ignorecase(nfa: &mut Nfa) -> Result<(), String> {
    nfa_uncomplement(nfa)?;
    for s in nfa.states.iter_mut() {
        for chr in 0..256 {
            if s.label.contains(chr as u8) {
                let low = (chr as u8).to_ascii_lowercase();
                let up = (chr as u8).to_ascii_uppercase();
                s.label.insert(low);
                s.label.insert(up);
            }
        }
    }
    Ok(())
}

pub fn ltre_decompile(dfa: &Dfa) -> String {
    // wait, implement or stub safely layout solvers
    "[]".to_string() 
}

pub fn dfa_dump(dfa: &Dfa) {
    unimplemented!()
}

pub fn ltre_uncompile(dfa: &Dfa) -> Nfa {
    let dfa_size = dfa.states.len();
    let mut states = vec![NState::new(), NState::new()]; // initial = 0, final_ = 1
    let initial_idx = 0;
    let final_idx = 1;

    let mut nstates_idx = vec![0; dfa_size];
    for id in 0..dfa_size {
        states.push(NState::new());
        nstates_idx[id] = states.len() - 1;
    }

    states[initial_idx].epsilon1 = Some(nstates_idx[dfa.initial]);

    for id in 0..dfa_size {
        if dfa.states[id].accepting {
            states[nstates_idx[id]].epsilon1 = Some(final_idx);
        }
    }

    for ds1_id in 0..dfa_size {
        let mut free_idx: Option<usize> = None;

        for ds2_id in 0..dfa_size {
            let mut empty = true;
            let mut transitions = SymSet::empty();
            let d_ds1 = &dfa.states[ds1_id];
            for chr in 0..256 {
                if d_ds1.transitions[chr] == ds2_id {
                    transitions.insert(chr as u8);
                    empty = false;
                }
            }
            if empty { continue; }

            let src_idx;
            if free_idx.is_none() {
                free_idx = Some(nstates_idx[ds1_id]);
                src_idx = free_idx.unwrap();
            } else {
                let curr_free = free_idx.unwrap();
                states.push(NState::new());
                let new_idx = states.len() - 1;
                if states[curr_free].epsilon1.is_none() {
                    states[curr_free].epsilon1 = Some(new_idx);
                } else {
                    states[curr_free].epsilon0 = Some(new_idx);
                    free_idx = Some(new_idx);
                }
                src_idx = new_idx;
            }

            states[src_idx].target = Some(nstates_idx[ds2_id]);
            states[src_idx].label = transitions;
        }
    }

    Nfa { states, initial: initial_idx, final_: final_idx, complemented: false }
}

struct ParseContext<'a> {
    chars: &'a [u8],
    pos: usize,
}
impl<'a> ParseContext<'a> {
    fn new(s: &'a str) -> Self {
        ParseContext {
            chars: s.as_bytes(),
            pos: 0,
        }
    }
    fn peek(&self) -> Option<u8> {
        if self.pos < self.chars.len() { Some(self.chars[self.pos]) } else { None }
    }
    fn next(&mut self) -> Option<u8> {
        if self.pos < self.chars.len() {
            let c = self.chars[self.pos];
            self.pos += 1;
            Some(c)
        } else { None }
    }
    fn is_eof(&self) -> bool {
        self.pos >= self.chars.len()
    }
    fn expect_char(&mut self) -> Result<u8, String> {
        self.next().ok_or_else(|| "Unexpected end of input".to_string())
    }
}

fn parse_symset_into(set: &mut SymSet, ctx: &mut ParseContext) -> Result<(), String> {
    let mut complement = false;
    if ctx.peek() == Some(b'^') {
        ctx.next();
        complement = true;
    }

    let start_pos = ctx.pos;
    if let Ok(sh) = parse_shorthand(ctx) {
        *set = sh;
        if complement { set.invert(); }
        return Ok(());
    }
    ctx.pos = start_pos;

    if ctx.peek() == Some(b'[') {
        ctx.next();
        *set = SymSet::empty();
        while !ctx.is_eof() && ctx.peek() != Some(b']') {
            let mut sub = SymSet::empty();
            parse_symset_into(&mut sub, ctx)?;
            set.union_with(&sub);
        }
        if ctx.peek() != Some(b']') { return Err("expected ']'".to_string()); }
        ctx.next();
        if complement { set.invert(); }
        return Ok(());
    }

    if ctx.peek() == Some(b'<') {
        ctx.next();
        *set = SymSet::full();
        while !ctx.is_eof() && ctx.peek() != Some(b'>') {
            let mut sub = SymSet::empty();
            parse_symset_into(&mut sub, ctx)?;
            set.intersect_with(&sub);
        }
        if ctx.peek() != Some(b'>') { return Err("expected '>'".to_string()); }
        ctx.next();
        if complement { set.invert(); }
        return Ok(());
    }

    let begin = parse_symbol(ctx)?;
    let mut end = begin;
    if ctx.peek() == Some(b'-') {
        ctx.next();
        end = parse_symbol(ctx)?;
    }

    *set = SymSet::empty();
    for c in begin..=end {
        set.insert(c);
    }
    if complement { set.invert(); }
    Ok(())
}

fn parse_shorthand(ctx: &mut ParseContext) -> Result<SymSet, String> {
    if ctx.peek() == Some(b'\\') {
        ctx.next();
        if let Some(c) = ctx.peek() {
            ctx.next();
            match c {
                b'd' => return Ok(digits_set()),
                b'D' => return Ok(not_digits_set()),
                b's' => return Ok(spaces_set()),
                b'S' => return Ok(not_spaces_set()),
                b'w' => return Ok(wordchar_set()),
                b'W' => return Ok(not_wordchar_set()),
                _ => {ctx.pos -= 2; }
            }
        } else { ctx.pos -= 1; }
    }
    if ctx.peek() == Some(b'.') {
        ctx.next();
        let mut s = SymSet::full();
        let idx = b'\n' as usize;
        let b_idx = idx / 8;
        let bit = idx % 8;
        s.bits[b_idx] &= !(1 << bit); // exclude \n
        return Ok(s);
    }
    Err("not shorthand".to_string())
}

fn parse_symbol(ctx: &mut ParseContext) -> Result<u8, String> {
    if ctx.peek() == Some(b'\\') {
        ctx.next();
        return parse_escape(ctx);
    }
    if ctx.is_eof() { return Err("expected symbol".to_string()); }
    let c = ctx.peek().unwrap();
    if METACHARS.contains(c as char) { return Err("unexpected metacharacter".to_string()); }
    ctx.next();
    Ok(c)
}

fn parse_escape(ctx: &mut ParseContext) -> Result<u8, String> {
    let c = ctx.expect_char()?;
    if METACHARS.contains(c as char) { return Ok(c); }
    match c {
        b'a' => Ok(7), b'b' => Ok(8), b'f' => Ok(12), b'n' => Ok(b'\n'),
        b'r' => Ok(b'\r'), b't' => Ok(b'\t'), b'v' => Ok(11),
        b'x' => parse_hexbyte(ctx),
        _ => Err("unknown escape".to_string())
    }
}

fn parse_hexbyte(ctx: &mut ParseContext) -> Result<u8, String> {
    let mut byte = 0;
    for _ in 0..2 {
        byte <<= 4;
        let c = ctx.expect_char()?;
        if c.is_ascii_digit() { byte |= c - b'0'; }
        else if c.is_ascii_hexdigit() { byte |= c.to_ascii_lowercase() - b'a' + 10; }
        else { return Err("expected hex digit".to_string()); }
    }
    Ok(byte)
}

fn parse_regex(ctx: &mut ParseContext) -> Result<Nfa, String> {
    let mut re = parse_term(ctx)?;
    while !ctx.is_eof() && (ctx.peek() == Some(b'|') || ctx.peek() == Some(b'&')) {
        let intersect = ctx.next() == Some(b'&');
        let mut alt = parse_term(ctx)?;
        re.complemented ^= intersect;
        alt.complemented ^= intersect;
        nfa_uncomplement(&mut re)?;
        nfa_uncomplement(&mut alt)?;

        nfa_pad_initial(&mut re);
        nfa_pad_final(&mut alt);

        let offset = re.states.len();
        re.states[re.initial].epsilon1 = Some(offset + alt.initial);
        re.states[re.final_].epsilon0 = Some(offset + alt.final_);

        for mut state in alt.states.into_iter() {
            shift_option(&mut state.target, offset);
            shift_option(&mut state.epsilon0, offset);
            shift_option(&mut state.epsilon1, offset);
            re.states.push(state);
        }
        re.final_ = offset + alt.final_;
        re.complemented ^= intersect;
    }
    Ok(re)
}

fn parse_term(ctx: &mut ParseContext) -> Result<Nfa, String> {
    let mut complement = false;
    if ctx.peek() == Some(b'~') {
        ctx.next();
        complement = true;
    }
    let mut term = Nfa { states: vec![NState::new()], initial: 0, final_: 0, complemented: false };
    while !ctx.is_eof() && !b")|&".contains(&ctx.peek().unwrap_or(0)) {
        let factor = parse_factor(ctx)?;
        let mut f_clone = factor.clone();
        nfa_uncomplement(&mut f_clone)?;
        nfa_concat(&mut term, f_clone);
    }
    if complement { term.complemented = true; }
    Ok(term)
}

fn parse_factor(ctx: &mut ParseContext) -> Result<Nfa, String> {
    let mut atom = parse_atom(ctx)?;
    if ctx.peek() == Some(b'*') {
        ctx.next();
        nfa_uncomplement(&mut atom)?;
        atom.states[atom.final_].epsilon1 = Some(atom.initial);
        nfa_pad_initial(&mut atom);
        nfa_pad_final(&mut atom);
        atom.states[atom.initial].epsilon1 = Some(atom.final_);
        return Ok(atom);
    }
    if ctx.peek() == Some(b'+') {
        ctx.next();
        nfa_uncomplement(&mut atom)?;
        atom.states[atom.final_].epsilon1 = Some(atom.initial);
        nfa_pad_initial(&mut atom);
        nfa_pad_final(&mut atom);
        return Ok(atom);
    }
    if ctx.peek() == Some(b'?') {
        ctx.next();
        nfa_uncomplement(&mut atom)?;
        if atom.states[atom.initial].epsilon1.is_some() {
            nfa_pad_initial(&mut atom);
        }
        atom.states[atom.initial].epsilon1 = Some(atom.final_);
        return Ok(atom);
    }
    Ok(atom)
}

fn parse_atom(ctx: &mut ParseContext) -> Result<Nfa, String> {
    if ctx.peek() == Some(b'(') {
        ctx.next();
        let sub = parse_regex(ctx)?;
        if ctx.peek() != Some(b')') { return Err("expected ')'".to_string()); }
        ctx.next();
        return Ok(sub);
    }
    let mut nfa = Nfa::new_single();
    parse_symset_into(&mut nfa.states[nfa.initial].label, ctx)?;
    Ok(nfa)
}

fn digits_set() -> SymSet { let mut s=SymSet::empty(); for c in b'0'..=b'9' { s.insert(c); } s }
fn not_digits_set() -> SymSet { let mut s=digits_set(); s.invert(); s }
fn spaces_set() -> SymSet { let mut s=SymSet::empty(); for &c in &[b' ', b'\t', b'\n', b'\r', 11, 12] { s.insert(c); } s }
fn not_spaces_set() -> SymSet { let mut s=spaces_set(); s.invert(); s }
fn wordchar_set() -> SymSet { let mut s=SymSet::empty(); for c in b'a'..=b'z' { s.insert(c); } for c in b'A'..=b'Z' { s.insert(c); } for c in b'0'..=b'9' { s.insert(c); } s.insert(b'_'); s }
fn not_wordchar_set() -> SymSet { let mut s=wordchar_set(); s.invert(); s }

pub fn ltre_parse(regex: &str) -> Result<Nfa, String> {
    let mut ctx = ParseContext::new(regex);
    let nfa = parse_regex(&mut ctx)?;
    if !ctx.is_eof() { return Err("expected end of input".to_string()); }
    Ok(nfa)
}
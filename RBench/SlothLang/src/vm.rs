use crate::SlothProgram;
use crate::*;

pub fn execute(sbin: &SlothProgram) -> i32 {
    let mut stack: Vec<i32> = Vec::new();
    let mut pc = 0;
    let codes = &sbin.codes;

    while pc < codes.len() {
        let op = codes[pc];

        match op {
            EXIT => {
                if stack.is_empty() {
                    return 0;
                }
                return stack.pop().unwrap_or(0);
            }
            ADD => {
                let b = stack.pop().unwrap_or(0);
                let a = stack.pop().unwrap_or(0);
                stack.push(a.wrapping_add(b));
                pc += 1;
            }
            SUB => {
                let b = stack.pop().unwrap_or(0);
                let a = stack.pop().unwrap_or(0);
                stack.push(a.wrapping_sub(b));
                pc += 1;
            }
            MULT => {
                let b = stack.pop().unwrap_or(0);
                let a = stack.pop().unwrap_or(0);
                stack.push(a.wrapping_mul(b));
                pc += 1;
            }
            DIV => {
                let b = stack.pop().unwrap_or(1); // avoid 0 div panic if corrupt
                let a = stack.pop().unwrap_or(0);
                if b != 0 {
                    stack.push(a / b);
                } else {
                    stack.push(0); // or panic
                }
                pc += 1;
            }
            COMP => {
                let b = stack.pop().unwrap_or(0);
                let a = stack.pop().unwrap_or(0);
                pc += 1;

                if pc >= codes.len() { break; }
                let comp_type = codes[pc];
                let res = match comp_type {
                    EQ => a == b,
                    NEQ => a != b,
                    LT => a < b,
                    LE => a <= b,
                    GT => a > b,
                    GE => a >= b,
                    _ => false,
                };
                stack.push(res as i32);
                pc += 1;
            }
            INP => {
                pc += 1;
                if pc >= codes.len() { break; }
                let inp_type = codes[pc];

                match inp_type {
                    INT => {
                        let mut input = String::new();
                        std::io::stdin().read_line(&mut input).unwrap_or_default();
                        let num: i32 = input.trim().parse().unwrap_or(0);
                        stack.push(num);
                    }
                    CHR => {
                        let mut input = String::new();
                        std::io::stdin().read_line(&mut input).unwrap_or_default();
                        let ch = input.chars().next().unwrap_or('\0');
                        stack.push(ch as i32);
                    }
                    _ => {}
                }
                pc += 1;
            }
            OUT => {
                pc += 1;
                if pc >= codes.len() { break; }
                let out_type = codes[pc];

                match out_type {
                    INT => {
                        let x = stack.pop().unwrap_or(0);
                        print!("{}", x);
                    }
                    CHR => {
                        let x = stack.pop().unwrap_or(0);
                        if let Some(c) = char::from_u32(x as u32) {
                            print!("{}", c);
                        }
                    }
                    _ => {}
                }
                pc += 1;
            }
            GOTO => {
                pc += 1;
                if pc >= codes.len() { break; }
                let jump_target = codes[pc] as usize;

                if stack.pop().unwrap_or(0) == 1 {
                    pc = jump_target;
                } else {
                    pc += 1;
                }
            }
            PUSH => {
                pc += 1;
                if pc >= codes.len() { break; }
                let val = codes[pc];
                stack.push(val as i32);
                pc += 1;
            }
            DUP => {
                let x = stack.pop().unwrap_or(0);
                stack.push(x);
                stack.push(x);
                pc += 1;
            }
            _ => {
                pc += 1; // Unknown OPCODE
            }
        }
    }

    stack.pop().unwrap_or(0)
}

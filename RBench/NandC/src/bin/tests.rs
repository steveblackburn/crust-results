use NandC::*;

fn check_add() -> bool {
    for a in 0..U4_MAX {
        for b in 0..U4_MAX {
            let my = add_u4(a, b);
            let h = (a.wrapping_add(b)) & 0b1111;
            if my != h {
                eprintln!("ERROR: Add failed with {}+{}:", a, b);
                eprintln!("  My  : {}", my);
                eprintln!("  Real: {}", h);
                return false;
            }
        }
    }
    eprintln!("Add works correctly");
    true
}

fn check_sub() -> bool {
    for a in 0..U4_MAX {
        for b in 0..U4_MAX {
            let my = sub_u4(a, b);
            let h = (a.wrapping_sub(b)) & 0b1111;
            if my != h {
                eprintln!("ERROR: Sub failed with {}-{}:", a, b);
                eprintln!("  My  : {}", my);
                eprintln!("  Real: {}", h);
                return false;
            }
        }
    }
    eprintln!("Sub works correctly");
    true
}

fn main() {
    assert!(check_add());
    assert!(check_sub());
    println!("All tests passed successfully.");
}
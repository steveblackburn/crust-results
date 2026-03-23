use SlothLang::parser::parse;
use SlothLang::vm::execute;

fn main() {
    // Test Parser
    let program = parse("../../CBench/SlothLang/Examples/HelloWorld.sloth").expect("Failed to parse HelloWorld");
    println!("TESTING PARSER (1/3)");
    assert_eq!(program.codes[0], 1);
    assert_eq!(program.codes[1], 3);
    assert_eq!(program.codes[2], 1);
    assert_eq!(program.codes[14], 8);
    assert_eq!(program.codes[17], 10);
    println!("----------------------------");

    let gamut = parse("../../CBench/SlothLang/Examples/Gamut.sloth").expect("Failed to parse Gamut");
    println!("TESTING PARSER (2/3)");
    let num_codes = 11;
    let mut histogram = vec![0; num_codes];
    
    for &code in &gamut.codes {
        let code_idx = code as usize;
        if code_idx > 0 && code_idx < num_codes {
            histogram[code_idx] += 1;
        }
    }

    for i in 1..num_codes {
        if i != 7 && i != 8 { // skip INP (7) / OUT (8) which might require user prompt setup solvers layout setup multipliers !!!
            assert!(histogram[i] > 0, "Missing opcode {}", i);
        }
    }
    println!("PARSER TEST PASSED");
    println!("----------------------------");

    // Test Execution
    let count_prog = parse("../../CBench/SlothLang/Examples/Count.sloth").expect("Failed to parse Count");
    println!("TESTING PROGRAM EXECUTION (3/3)");
    let x = execute(&count_prog);
    println!("Returned: {}", x);
    assert_eq!(x, 11);
    println!("EXECUTION TEST PASSED");
}
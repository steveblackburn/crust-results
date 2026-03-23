// signal_designer.rs
#[derive(Default)]
pub struct Signal {
    pub signal: Vec<f32>, // the values of the signal at each time point
    pub dt: f32,          // the sampling time for the signal
    pub length: i32,      // length of the signal in seconds
}
pub fn deleteSignal(signal: &mut Signal) {
    signal.signal.clear();
}

pub fn cliSignalSelector(signal: &mut Signal) {
    println!("Please select the Signal:");
    println!("1 - step");
    println!("2 - customa");
    print!("Select: ");
    use std::io::{self, Write};
    let _ = io::stdout().flush();
    
    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_ok() {
        let choice = input.trim().parse::<i32>().unwrap_or(0);
        if choice == 1 {
            selectStepSignal(signal);
        } else if choice == 2 {
            selectCustomASignal(signal);
        }
    }
}

fn selectStepSignal(signal: &mut Signal) {
    signal.length = 1000;
    signal.dt = 0.01; // DT01 in C
    signal.signal.clear();

    let mut i = 0.0;
    while i < 0.3 {
        signal.signal.push(0.0);
        i += signal.dt;
    }
    // C had: for(float i = 0.3 + signal->dt; i < 10.0; i += signal->dt)
    let mut i = 0.3 + signal.dt;
    while i < 10.0 {
        signal.signal.push(1.0);
        i += signal.dt;
    }
    signal.length = signal.signal.len() as i32;
}

fn selectCustomASignal(signal: &mut Signal) {
    signal.length = 1002;
    signal.dt = 0.01; // DT01
    signal.signal.clear();

    let mut i = 0.0;
    while i < 1.0 {
        signal.signal.push(0.0);
        i += signal.dt;
    }
    let mut i = 1.0;
    while i < 3.0 {
        signal.signal.push(30.0);
        i += signal.dt;
    }
    let mut i = 3.0;
    while i < 5.0 {
        signal.signal.push(15.0);
        i += signal.dt;
    }
    let mut i = 5.0;
    while i < 8.0 {
        signal.signal.push(5.0);
        i += signal.dt;
    }
    let mut i = 8.0;
    while i < 9.0 {
        signal.signal.push(25.0);
        i += signal.dt;
    }
    let mut i = 9.0;
    while i < 10.0 {
        signal.signal.push(0.0);
        i += signal.dt;
    }
    signal.length = signal.signal.len() as i32;
}
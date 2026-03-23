// activation_fnc.rs
/// Hyperbolic tangent activation function (scaled).
pub fn tangenth(x: f32) -> f32 {
    x.tanh() * 5.0
}

pub fn sigmoid(x: f32) -> f32 {
    1.0 / (1.0 + (-x).exp())
}

pub fn selectTangActivationFunction(func_ptr: &mut Option<fn(f32) -> f32>) {
    *func_ptr = Some(tangenth);
}

pub fn selectSigmActivationFunction(func_ptr: &mut Option<fn(f32) -> f32>) {
    *func_ptr = Some(sigmoid);
}

pub fn selectActivationFunction(func_ptr: &mut Option<fn(f32) -> f32>) {
    println!("Please select the AF:");
    println!("1 - tanh");
    println!("2 - sigmoid");
    print!("Select: ");
    
    use std::io::{self, Write};
    let _ = io::stdout().flush();

    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_ok() {
        let choice = input.trim().parse::<i32>().unwrap_or(0);
        if choice == 1 {
            *func_ptr = Some(tangenth);
        } else if choice == 2 {
            *func_ptr = Some(sigmoid);
        }
    }
}
// input_toolbox.rs
use crate::model_system::SystemNN;
/// Input preparation for NN type one.
pub fn typeOne(data: &mut [f32]) {
    // data[0] - dt
    // data[1] - e[t], data[2] - u[t], data[3] - y[t]
    // data[4] - de[t], data[5] - ie[t], data[6] - dy[t], data[7] - ddy[t], data[8] - du[t]
    // data[9] - e[t-1], data[10] - u[t-1], data[11] - y[t-1], data[12] - dy[t-1]

    let dt = data[0];
    if dt == 0.0 { return; }

    // e -> de, ie, prev
    data[4] = (data[1] - data[9]) / dt;
    data[5] += data[1];
    data[9] = data[1];

    // u -> du, prev
    data[8] = (data[2] - data[10]) / dt;
    data[10] = data[2];

    // y -> dy, ddy, prev
    data[6] = (data[3] - data[11]) / dt;
    data[7] = (data[6] - data[12]) / dt;
    data[11] = data[3];
    data[12] = data[6];
}
/// Input preparation for NN type two.
pub fn typeTwo(data: &mut [f32]) {
    // empty in C
}
/// Constructs input arrays for type one networks.
fn makeInputDataSystem(system_nn: &mut crate::model_system::SystemNN, size: usize, full: usize) {
    system_nn.input_data = vec![0.0; full];
    system_nn.input_data_size = vec![full as i32, 1, (size + 1) as i32];
    
    // sizing is 8 in typeOne
    system_nn.input_types = vec![0; size];
    system_nn.input_types[0] = 0;  // e
    system_nn.input_types[1] = 1;  // u
    system_nn.input_types[2] = 2;  // y
    system_nn.input_types[3] = 4;  // de
    system_nn.input_types[4] = 5;  // ie
    system_nn.input_types[5] = 9;  // dy
    system_nn.input_types[6] = 10; // ddy
    system_nn.input_types[7] = 6;  // du
}
/// Constructs input arrays for type two networks.
fn makeInputDataSystemTwo(system_nn: &mut crate::model_system::SystemNN, size: usize, full: usize) {
    system_nn.input_data = vec![0.0; full];
    system_nn.input_data_size = vec![full as i32, 1, (size + 1) as i32];
    
    system_nn.input_types = vec![0; size];
    system_nn.input_types[0] = 0;  // e
    system_nn.input_types[1] = 1;  // u
    system_nn.input_types[2] = 2;  // y
}
/// Lets the user select an input-preparation function and sets up the corresponding system config.
pub fn selectInputNNFunction(func_ptr: &mut Option<fn(&mut [f32])>, system_nn: &mut crate::model_system::SystemNN) {
    println!("Please select the AF:");
    println!("1 - typeOne");
    println!("2 - typeTwo (SD)");
    print!("Select: ");

    use std::io::{self, Write};
    let _ = io::stdout().flush();

    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_ok() {
        let choice = input.trim().parse::<i32>().unwrap_or(0);
        if choice == 1 {
            *func_ptr = Some(typeOne);
            makeInputDataSystem(system_nn, 8, 13);
        } else if choice == 2 {
            *func_ptr = Some(typeTwo);
            makeInputDataSystemTwo(system_nn, 3, 4);
        }
    }
}
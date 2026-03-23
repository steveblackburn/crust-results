// systems_builder.rs
use crate::pid_controller;
pub fn linear(data: &mut [f32]) -> f32 {
    data[0]
}

pub fn complexYDot(data: &mut [f32]) -> f32 {
    // 0 - u, 1 - dt, 2 - y, 3 - dot_y
    data[2] = data[2] + data[0] * data[1];
    data[2]
}

pub fn complexYDddot(data: &mut [f32]) -> f32 {
    // 0 - u, 5 - dddot_y, 2 - ddot_y, 3 - dot_y, 4 - y, 1 - dt
    // y_dddot = (u(i) - a*y_ddot(i-1) - b*y_dot(i-1) - c*y(i-1))
    data[5] = data[0] - 2.0 * data[2] - 3.0 * data[3] - 4.0 * data[4];

    data[2] = data[2] + data[5] * data[1]; // y_ddot(i) = y_ddot(i-1) + y_dddot * dt;
    data[3] = data[3] + data[2] * data[1]; // y_dot(i)  = y_dot(i-1)  + y_ddot(i) * dt;
    data[4] = data[4] + data[3] * data[1]; // y(i)      = y(i-1)      + y_dot(i)  * dt;

    data[4]
}

pub fn selectSystem(func_ptr: &mut Option<fn(&mut [f32]) -> f32>) -> i32 {
    println!("Please select the system:");
    println!("1 - linear");
    println!("2 - complexYDddot");
    println!("3 - complexYDot");
    print!("Select: ");

    use std::io::{self, Write};
    let _ = io::stdout().flush();

    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_ok() {
        let choice = input.trim().parse::<i32>().unwrap_or(0);
        if choice == 1 {
            *func_ptr = Some(linear);
            return 2;
        } else if choice == 2 {
            *func_ptr = Some(complexYDddot);
            return 6;
        } else if choice == 3 {
            *func_ptr = Some(complexYDot);
            return 4;
        }
    }
    std::process::exit(0);
}
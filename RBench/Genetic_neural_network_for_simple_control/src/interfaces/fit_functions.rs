use crate::fit_functions;
use crate::population;
use crate::pid_controller;
use crate::signal_designer;
use crate::model_system;
use crate::neural_network;
use std::fs::File;
pub fn pidFitFunction(population: &mut population::Pop, fit: &mut Vec<f32>, pid: &mut pid_controller::PID) {
    let csv = 0;
    // Create a dummy file pointer or equivalent for Rust
    let mut dummy_file = std::fs::File::create("/tmp/trash_pid").unwrap(); 

    for i in 0..population.rows {
        if let Some(ref mut data) = pid.dataSystem {
            for val in data.iter_mut() {
                *val = 0.0;
            }
        }

        pid.Kp = population.pop[i][0];
        pid.Ki = population.pop[i][1];
        pid.Kd = population.pop[i][2];
        pid.tauD = population.pop[i][3];

        pid_controller::makeSimulationOfSignal(pid, &mut dummy_file, csv);

        if i < fit.len() {
             fit[i] = pid.fit;
        } else {
             fit.push(pid.fit);
        }
    }
}

pub fn nnFitFunction(population: &mut population::Pop, fit: &mut Vec<f32>, nn: &mut model_system::SystemNN) {
    let mut dummy_file = std::fs::File::create("/tmp/trash_nn").unwrap();

    for i in 0..population.rows {
        for val in nn.data_system.iter_mut() {
            *val = 0.0;
        }

        neural_network::fillMatrixesNN(&mut nn.neural_network, &population.pop[i]);

        model_system::makeSimulationOfSignalNN(nn, &mut dummy_file, false);

        if i < fit.len() {
             fit[i] = nn.fit;
        } else {
             fit.push(nn.fit);
        }
    }
}
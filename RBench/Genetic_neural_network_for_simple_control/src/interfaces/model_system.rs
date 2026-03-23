// model_system.rs
use crate::neural_network::{NN, NNInput};
use crate::signal_designer::Signal;
use std::fs::File;
use std::io::Write;
#[derive(Default)]
/// Represents a neural network-based system with simulation data and signal processing.
pub struct SystemNN {
    pub input_sys: Option<fn(&mut [f32])>,
    pub input_data: Vec<f32>,
    pub input_data_size: Vec<i32>,
    pub input_types: Vec<usize>,
    pub signal: Option<Box<Signal>>,
    pub output: Option<Box<Signal>>,
    pub data_system: Vec<f32>,
    pub size_data_system: usize,
    pub fit: f32,
    pub max_counter: i32,
    pub steady_rise_check: i32,
    pub neural_network: Box<NN>,
    pub func_system: Option<fn(&mut [f32]) -> f32>,
    pub max_sys: f32,
    pub min_sys: f32,
}
pub fn createNNSystem(system_nn: &mut SystemNN, input: &mut NNInput) {
    let mut func_sys: Option<fn(&mut [f32])> = None;
    crate::input_toolbox::selectInputNNFunction(&mut func_sys, system_nn);
    system_nn.input_sys = func_sys;

    if system_nn.input_data_size.len() >= 3 {
        input.neuronsSize[0] = (system_nn.input_data_size[2] - 1) as usize;
    }

    input.normalizationMatrix = [vec![0.0; input.neuronsSize[0]], vec![0.0; input.neuronsSize[0]]];
    input.denormalizationMatrix = [vec![0.0; 1], vec![0.0; 1]];

    let mut nn = Box::new(NN::default());
    crate::neural_network::createNeuralNetwork(input.clone(), &mut nn);
    system_nn.neural_network = nn;

    let mut sig = Box::new(crate::signal_designer::Signal::default());
    crate::signal_designer::cliSignalSelector(&mut sig);
    system_nn.signal = Some(sig);

    let mut func_system: Option<fn(&mut [f32]) -> f32> = None;
    let size = crate::systems_builder::selectSystem(&mut func_system);
    system_nn.func_system = func_system;

    system_nn.data_system = vec![0.0; size as usize];
    system_nn.size_data_system = size as usize;

    let mut out_sig = Box::new(crate::signal_designer::Signal::default());
    if let Some(ref s) = system_nn.signal {
        out_sig.length = s.length;
        out_sig.dt = s.dt;
        out_sig.signal = vec![0.0; s.length as usize];
    }
    system_nn.output = Some(out_sig);
}

pub fn clearNNSystem(system_nn: &mut SystemNN) {
    // Rust handles Drop automatically
}

pub fn cleanNNSystem(system_nn: &mut SystemNN) {
    if let Some(ref mut out) = system_nn.output {
        for val in out.signal.iter_mut() {
            *val = 0.0;
        }
    }
    for val in system_nn.data_system.iter_mut() {
        *val = 0.0;
    }
    if let Some(ref sig) = system_nn.signal {
        if system_nn.data_system.len() > 1 {
            system_nn.data_system[1] = sig.dt;
        }
    }

    for val in system_nn.input_data.iter_mut() {
        *val = 0.0;
    }
    if let Some(ref sig) = system_nn.signal {
        if !system_nn.input_data.is_empty() {
             system_nn.input_data[0] = sig.dt;
        }
    }

    system_nn.steady_rise_check = 0;
    system_nn.max_counter = 0;
    system_nn.fit = 0.0;
}

pub fn getMaxMinSignalValues(signal: &crate::signal_designer::Signal, max: &mut f32, min: &mut f32) {
    *max = 0.0;
    *min = 0.0;

    for &val in &signal.signal {
        if val > *max {
            *max = val;
        } else if val < *min {
            *min = val;
        }
    }
}

pub fn findUOneRound(system_nn: &mut SystemNN, for_values: &[f32; 3], data: &mut [f32; 12]) {
    let mut min = f32::MAX;
    let mut max_sig = 0.0;
    let mut min_sig = 0.0;

    if let Some(ref sig) = system_nn.signal {
        getMaxMinSignalValues(sig, &mut max_sig, &mut min_sig);
    }

    // range loops
    let mut cur_value = for_values[0];
    let end_value = for_values[1];
    let step_value = for_values[2];

    let dt = if let Some(ref sig) = system_nn.signal { sig.dt } else { 0.01 };

    while cur_value < end_value {
        let mut max_y = 0.0; let mut max_dy = 0.0; let mut max_ddy = 0.0;
        let mut max_e = 0.0; let mut max_de = 0.0; let mut max_dde = 0.0;

        let mut count = 0; let mut pre_y = 0.0; let mut pre_dy = 0.0; let mut iy = 0.0;
        let mut iu = 0.0; let mut pre_e = 0.0; let mut pre_de = 0.0; let mut ie = 0.0;
        let mut penalty = 0.0; let mut sum = 0.0;

        for x in system_nn.data_system.iter_mut() { *x = 0.0; }
        if system_nn.data_system.len() > 1 { system_nn.data_system[1] = dt; }

        let sig_len = if let Some(ref sig) = system_nn.signal { sig.length } else { 0 };
        
        for j_idx in 0..sig_len {
            let j = (j_idx as f32) * dt;
            if j < 1.0 {
                system_nn.data_system[0] = 0.0;
            } else {
                system_nn.data_system[0] = cur_value;
            }

            let sys_output = if let Some(func) = system_nn.func_system {
                func(&mut system_nn.data_system)
            } else {
                0.0
            };

            if sys_output > system_nn.max_sys { penalty = 50000.0; }
            else if sys_output < system_nn.min_sys { penalty = 50000.0; }

            let dy = (sys_output - pre_y) / dt;
            let ddy = (dy - pre_dy) / dt;

            let de = (max_sig - sys_output - pre_e) / dt;
            let dde = (de - pre_de) / dt;

            pre_y = sys_output;
            pre_dy = dy;
            pre_e = max_sig - sys_output;
            pre_de = de;

            if sys_output > max_y { max_y = sys_output; }
            if pre_e > max_e { max_e = pre_e; }
            if dy > max_dy { max_dy = dy; }
            if ddy > max_ddy { max_ddy = ddy; }
            if de > max_de { max_de = de; }
            if dde > max_dde { max_dde = dde; }

            iy += sys_output;
            iu += cur_value;
            ie += pre_e;

            if j_idx as f32 > (sig_len as f32) - 1.0 {
                sum += sys_output;
                count += 1;
            }
        }

        let avg_count = if count > 0 { count as f32 } else { 1.0 };
        let mut analyzed_value = max_sig - (sum / avg_count) + penalty;
        analyzed_value = analyzed_value.abs();

        let iy_abs = iy.abs();
        let iu_abs = iu.abs();
        let ie_abs = ie.abs();

        if analyzed_value < min {
            min = analyzed_value;
            data[0] = max_e;
            data[1] = cur_value;
            data[2] = max_y;
            data[3] = max_de;
            data[4] = max_dde;
            data[5] = ie_abs;
            data[6] = cur_value / dt;
            // data[7] setup mismatch in C: data[7] = data[7]/dt ?? 
            data[7] = 0.0; 
            data[8] = iu_abs;
            data[9] = max_dy;
            data[10] = max_ddy;
            data[11] = iy_abs;
        }

        cur_value += step_value;
    }
}

pub fn findUForSystemAndSignal(system_nn: &mut SystemNN, data: &mut [f32; 12]) {
    let for_value_one = [0.0, 10000.0, 1000.0];
    findUOneRound(system_nn, &for_value_one, data);

    let for_value_two = [data[1] - 100.0, data[1] + 100.0, 10.0];
    findUOneRound(system_nn, &for_value_two, data);

    let for_value_three = [data[1] - 10.0, data[1] + 10.0, 1.0];
    findUOneRound(system_nn, &for_value_three, data);
}

pub fn makeDerivation(x: f32, x_t: f32, dt: f32) -> f32 {
    if dt != 0.0 { (x - x_t) / dt } else { 0.0 }
}

pub fn createDeNormalization(system_nn: &mut SystemNN) {
    let mut data = [0.0; 12];
    findUForSystemAndSignal(system_nn, &mut data);

    let mut normalization = [vec![0.0; 12], vec![0.0; 12]];

    for idx in 0..12 {
         let val = data[idx];
         normalization[0][idx] = val;
         normalization[1][idx] = -val;
    }

    normalization[0][1] *= 10.0;
    normalization[1][1] *= 10.0;

    let types_len = system_nn.input_types.len();
    for i in 0..types_len {
         let type_idx = system_nn.input_types[i];
         if type_idx < 12 {
             system_nn.neural_network.normalizationMatrix[0][i] = normalization[0][type_idx];
             system_nn.neural_network.normalizationMatrix[1][i] = normalization[1][type_idx];
         }
    }

    system_nn.neural_network.denormalizationMatrix[0][0] = normalization[0][1];
    system_nn.neural_network.denormalizationMatrix[1][0] = normalization[1][1];
}

pub fn makeSimulationOfSignalNN<W: Write>(system: &mut SystemNN, writer: &mut W, csv: bool) {
    cleanNNSystem(system);
    crate::neural_network::clearSDMemory(&mut system.neural_network);

    let mut neural_output = 0.0;
    let mut system_output = 0.0;

    let sig_len = if let Some(ref sig) = system.signal { sig.length } else { 0 };
    for i in 1..sig_len as usize {
        let sig_val = system.signal.as_ref().unwrap().signal[i];
        let out_prev = system.output.as_ref().unwrap().signal[i - 1];

        let error = sig_val - out_prev;

        if system.input_data.len() > 3 {
            system.input_data[1] = error;
            system.input_data[2] = neural_output;
            system.input_data[3] = system_output;
        }

        if let Some(func) = system.input_sys {
            func(&mut system.input_data);
        }

        let n_sz = system.neural_network.neuronsSize[0];
        let mut input_matrix = crate::matrix_math::Matrix {
            matrix: vec![vec![0.0; 1]; n_sz],
            sizes: vec![n_sz, 1],
        };

        if system.input_data_size.len() >= 3 {
            let start_idx = system.input_data_size[1] as usize;
            let _end_idx = system.input_data_size[2] as usize;
            for j_idx in 0..n_sz {
                if start_idx + j_idx < system.input_data.len() {
                    input_matrix.matrix[j_idx][0] = system.input_data[start_idx + j_idx];
                }
            }
        }

        let mut output_matrix = crate::matrix_math::Matrix {
            matrix: vec![vec![0.0; 1]; 1],
            sizes: vec![1, 1],
        };

        crate::neural_network::oneCalculation(&mut system.neural_network, &mut input_matrix, &mut output_matrix);

        let n_out = output_matrix.matrix[0][0];
        system.data_system[0] = n_out;
        neural_output = n_out;

        let sys_out = if let Some(func) = system.func_system {
            func(&mut system.data_system)
        } else {
            0.0
        };

        let mut clamped_out = sys_out;
        if clamped_out > system.max_sys {
            clamped_out = system.max_sys;
            system.max_counter += 1;
        } else if clamped_out < system.min_sys {
            clamped_out = system.min_sys;
            system.max_counter += 1;
        }

        system.output.as_mut().unwrap().signal[i] = clamped_out;
        system_output = clamped_out;

        if csv {
            let _ = writeln!(writer, "{},{},{},{}", clamped_out, sig_val, n_out, clamped_out);
        }

        let diff = (sig_val - clamped_out).abs();
        system.fit += diff;

        if out_prev > clamped_out {
            system.steady_rise_check += 1;
        }
    }
}
use crate::systems_builder;
// pid_controller.rs
use std::fs::File;
use crate::signal_designer::Signal;
#[derive(Default)]
pub struct PID {
    // constants not changed in calculations
    pub Kp: f32,
    pub Ki: f32,
    pub Kd: f32,
    pub tauI: f32,
    pub tauD: f32,
    // values used in process of the calculations
    pub prevError: f32,
    pub proportiError: f32,
    pub integralError: f32,
    pub differenError: f32,
    // input values
    pub signal: Option<Box<Signal>>,  // Assuming ownership
    pub func_system: Option<fn(&mut [f32]) -> f32>,
    // memory of output
    pub output: Option<Box<Signal>>,  // Assuming ownership
    pub dataSystem: Option<Box<[f32]>>,
    pub sizeDataSystem: i32,
    // the limits
    pub limMaxInt: f32,
    pub limMinInt: f32,
    pub limMax: f32,
    pub limMin: f32,
    // the fit value of pid run
    pub fit: f32,
    // the check for steady rise pid
    pub steadyRiseCheck: i32,
    // signal oscillation counter
    pub maxCounter: i32,
}
pub fn createNewPidController(pid: &mut PID) {
    pid.Kp = 0.0;
    pid.Ki = 0.0;
    pid.Kd = 0.0;
    pid.tauD = 1.0;
    pid.tauI = 1.0;

    let mut sig = Box::new(Signal::default());
    crate::signal_designer::cliSignalSelector(&mut sig);
    pid.signal = Some(sig);

    let mut func_system: Option<fn(&mut [f32]) -> f32> = None;
    let size = crate::systems_builder::selectSystem(&mut func_system);
    pid.func_system = func_system;

    pid.dataSystem = Some(vec![0.0; size as usize].into_boxed_slice());
    pid.sizeDataSystem = size;

    let mut out_sig = Box::new(Signal::default());
    if let Some(ref s) = pid.signal {
        out_sig.length = s.length;
        out_sig.dt = s.dt;
        out_sig.signal = vec![0.0; s.length as usize];
    }
    pid.output = Some(out_sig);

    pid.prevError = 0.0;
    pid.integralError = 0.0;
}

pub fn deletePid(pid: &mut PID) {
    pid.signal = None;
    pid.output = None;
    pid.dataSystem = None;
}

pub fn resetOutputMemoryPid(pid: &mut PID) {
    if let Some(ref mut out) = pid.output {
        for val in out.signal.iter_mut() {
            *val = 0.0;
        }
    }
    if let Some(ref mut data) = pid.dataSystem {
        for val in data.iter_mut() {
            *val = 0.0;
        }
        if let Some(ref sig) = pid.signal {
            data[1] = sig.dt;
        }
    }

    pid.proportiError = 0.0;
    pid.integralError = 0.0;
    pid.differenError = 0.0;
    pid.prevError = 0.0;
    pid.steadyRiseCheck = 1;
    pid.maxCounter = 0;
}

pub fn makeSimulationOfSignal(pid: &mut PID, csv_file: &mut File, csv: i32) {
    resetOutputMemoryPid(pid);
    pid.fit = 0.0;

    let sig_len = if let Some(ref sig) = pid.signal {
        sig.length as usize
    } else {
        0
    };

    if sig_len <= 2 {
        return;
    }

    use std::io::Write;

    for i in 2..sig_len {
        let signal_val = pid.signal.as_ref().unwrap().signal[i];
        let output_val_prev = pid.output.as_ref().unwrap().signal[i - 1];
        let output_val_prev2 = pid.output.as_ref().unwrap().signal[i - 2];

        let error = signal_val - output_val_prev;
        pid.proportiError = pid.Kp * error;
        
        let dt = pid.signal.as_ref().unwrap().dt;
        pid.integralError += 0.5 * pid.Ki * (error + pid.prevError) * dt;

        pid.differenError = -(2.0 * pid.Kd * (output_val_prev - output_val_prev2)
            + (2.0 * pid.tauD - dt) * pid.differenError)
            / (2.0 * pid.tauD + dt);

        if pid.integralError > pid.limMaxInt {
            pid.integralError = pid.limMaxInt;
        } else if pid.integralError < pid.limMinInt {
            pid.integralError = pid.limMinInt;
        }

        if let Some(ref mut data) = pid.dataSystem {
            data[0] = pid.proportiError + pid.integralError + pid.differenError;
        }

        let sys_out = if let Some(func) = pid.func_system {
            func(pid.dataSystem.as_mut().unwrap())
        } else {
            0.0
        };

        pid.output.as_mut().unwrap().signal[i] = sys_out;

        let mut clamped_out = sys_out;
        if clamped_out > pid.limMax {
            clamped_out = pid.limMax;
            pid.maxCounter += 1;
        } else if clamped_out < pid.limMin {
            clamped_out = pid.limMin;
            pid.maxCounter += 1;
        }
        pid.output.as_mut().unwrap().signal[i] = clamped_out;

        if csv == 1 {
            let _ = writeln!(
                csv_file,
                "{},{},{},{},{}",
                pid.proportiError,
                pid.integralError,
                pid.differenError,
                clamped_out,
                signal_val
            );
        }

        pid.prevError = error;
        let diff = signal_val - clamped_out;
        pid.fit += diff.abs();

        if pid.output.as_ref().unwrap().signal[i - 1] > clamped_out {
            pid.steadyRiseCheck = 0;
        }
    }

    if pid.steadyRiseCheck == 1 {
        pid.fit = f32::MAX;
    } else if pid.maxCounter > (sig_len as i32) / 100 {
        pid.fit = f32::MAX;
    }
}
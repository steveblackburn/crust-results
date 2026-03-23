// neural_network.rs
use crate::population::Pop;
use crate::matrix_math::Matrix;
#[derive(Debug, Clone, Default)]
/// Structure representing the neural network definition.
pub struct NN {
    pub AW: Vec<Matrix>,                        // Weight matrices for each layer (AW)
    pub BW: Vec<Matrix>,                        // Bias matrices for each layer (BW)
    pub neuronsSize: Vec<usize>,               // Number of neurons per layer
    pub layerNumber: usize,                    // Number of layers (including input/output)
    pub countOfValues: usize,                 // Total number of parameters (weights + biases)
    pub normalizationMatrix: [Vec<f32>; 2],    // [0] = max, [1] = min for inputs
    pub denormalizationMatrix: [Vec<f32>; 2],  // [0] = max, [1] = min for outputs
    pub func_ptr: Option<fn(f32) -> f32>,       // Activation function
    pub layerType: Vec<i32>,                    // Type per layer (0 = FF, 1 = SD)
    pub sdNeuronsTypes: Vec<Vec<u8>>,         // Neuron types per SD layer (0 = straight, 1 = S, 2 = D)
    pub SDMemory: Vec<Matrix>,                 // Memory for each SD layer (one Matrix per SD layer)
}
#[derive(Debug, Clone, Default)]
/// Input structure used to create an NN instance.
pub struct NNInput {
    pub neuronsSize: Vec<usize>,               // Number of neurons per layer
    pub layerNumber: usize,                    // Total number of layers
    pub normalizationMatrix: [Vec<f32>; 2],    // [0] = max, [1] = min for inputs
    pub denormalizationMatrix: [Vec<f32>; 2],  // [0] = max, [1] = min for outputs
    pub layerType: Vec<i32>,                    // Type per hidden layer
    pub sdNumber: usize,                       // Number of SD layers
}
fn clearNNInput(input: NNInput) {
    // Rust automatically drops owned vectors
}

pub fn createNeuralNetwork(input: NNInput, neural_network: &mut NN) {
    neural_network.layerNumber = input.layerNumber;
    neural_network.neuronsSize = input.neuronsSize.clone();
    neural_network.layerType = input.layerType.clone();

    let mut globalIndexSD = 0;
    for i in 0..neural_network.layerNumber {
        if neural_network.layerType[i] == 1 {
            let n_size = neural_network.neuronsSize[i];
            let mut types = vec![0; n_size];
            for j in 0..(n_size / 2) {
                types[j] = 0;
            }
            let midIndexSlice = (n_size / 2) + (n_size - n_size / 2) / 2;
            for j in (n_size / 2)..midIndexSlice {
                types[j] = 1;
            }
            for j in midIndexSlice..n_size {
                types[j] = 2;
            }
            neural_network.sdNeuronsTypes.push(types);

            let sd_mem = Matrix {
                matrix: vec![vec![0.0; 1]; n_size],
                sizes: vec![n_size, 1],
            };
            neural_network.SDMemory.push(sd_mem);
            globalIndexSD += 1;
        }
    }

    neural_network.normalizationMatrix = input.normalizationMatrix.clone();
    neural_network.denormalizationMatrix = input.denormalizationMatrix.clone();

    let mut func: Option<fn(f32) -> f32> = None;
    crate::activation_fnc::selectActivationFunction(&mut func);
    neural_network.func_ptr = func;

    let mut layerIndex = 0;
    neural_network.countOfValues = 0;

    for _i in 0..(neural_network.layerNumber - 1) {
        let rows_aw = neural_network.neuronsSize[layerIndex + 1];
        let cols_aw = neural_network.neuronsSize[layerIndex];
        let aw = Matrix {
            matrix: vec![vec![0.0; cols_aw]; rows_aw],
            sizes: vec![rows_aw, cols_aw],
        };
        neural_network.AW.push(aw);

        let rows_bw = neural_network.neuronsSize[layerIndex + 1];
        let bw = Matrix {
            matrix: vec![vec![0.0; 1]; rows_bw],
            sizes: vec![rows_bw, 1],
        };
        neural_network.BW.push(bw);

        neural_network.countOfValues += rows_aw * cols_aw + rows_bw;
        layerIndex += 1;
    }

    if layerIndex > 0 {
        neural_network.countOfValues -= neural_network.neuronsSize[layerIndex];
    }

    let last_idx = neural_network.layerNumber - 2;
    for x in 0..neural_network.BW[last_idx].sizes[0] {
        for y in 0..neural_network.BW[last_idx].matrix[x].len() {
            neural_network.BW[last_idx].matrix[x][y] = 0.0;
        }
    }
}

pub fn clearNeuralNetwork(neural_network: NN) {
    // Drops handles automatically
}

pub fn fillMatrixesNN(neural_network: &mut NN, population: &[f32]) {
    let mut globalIndex = 0;

    for i in 0..(neural_network.layerNumber - 1) {
        for x in 0..neural_network.AW[i].sizes[0] {
            for y in 0..neural_network.AW[i].sizes[1] {
                if globalIndex < population.len() {
                    neural_network.AW[i].matrix[x][y] = population[globalIndex];
                    globalIndex += 1;
                }
            }
        }

        if i < neural_network.layerNumber - 2 {
            for x in 0..neural_network.BW[i].sizes[0] {
                for y in 0..neural_network.BW[i].sizes[1] {
                    if globalIndex < population.len() {
                        neural_network.BW[i].matrix[x][y] = population[globalIndex];
                        globalIndex += 1;
                    }
                }
            }
        }
    }
}

pub fn clearSDMemory(neural_network: &mut NN) {
    let mut globalIndex = 0;
    for i in 0..neural_network.layerNumber {
        if neural_network.layerType[i] == 1 {
            for j in 0..neural_network.neuronsSize[i] {
                neural_network.SDMemory[globalIndex].matrix[j][0] = 0.0;
            }
            globalIndex += 1;
        }
    }
}

pub fn deNormalizationProcess(neural_network: &mut NN, input: &mut Matrix, way: i32) {
    let mut rMin;
    let mut rMax;
    let mut tMin;
    let mut tMax;

    println!("deNormalizationProcess - way: {}, input.sizes[0]: {}", way, input.sizes[0]);
    for i in 0..input.sizes[0] {
        if way == 0 {
            rMin = neural_network.normalizationMatrix[1][i];
            rMax = neural_network.normalizationMatrix[0][i];
            tMin = -1.0;
            tMax = 1.0;
        } else {
            rMin = -1.0;
            rMax = 1.0;
            let d_max = neural_network.denormalizationMatrix[0].len();
            let d_min = neural_network.denormalizationMatrix[1].len();
            tMin = if d_min > 0 { neural_network.denormalizationMatrix[1][i % d_min] } else { 0.0 };
            tMax = if d_max > 0 { neural_network.denormalizationMatrix[0][i % d_max] } else { 0.0 };
        }

        let diff_r = rMax - rMin;
        let diff_t = tMax - tMin;

        let val = ((input.matrix[i][0] - rMin) / diff_r) * diff_t + tMin;
        input.matrix[i][0] = val;

        if way == 0 {
            if input.matrix[i][0] > 1.0 {
                input.matrix[i][0] = 1.0;
            } else if input.matrix[i][0] < -1.0 {
                input.matrix[i][0] = -1.0;
            }
        } else {
            let d_max = neural_network.denormalizationMatrix[0].len();
            let d_min = neural_network.denormalizationMatrix[1].len();
            let max_val = if d_max > 0 { neural_network.denormalizationMatrix[0][i % d_max] } else { 0.0 };
            let min_val = if d_min > 0 { neural_network.denormalizationMatrix[1][i % d_min] } else { 0.0 };

            if input.matrix[i][0] > max_val {
                input.matrix[i][0] = max_val;
            } else if input.matrix[i][0] < min_val {
                input.matrix[i][0] = min_val;
            }
        }
    }
}

fn makeSDLayerAction(
    neural_network: &mut NN,
    input: &mut Matrix,
    sd_index: usize,
    layer_index: usize,
) {
    let mut d_sd_memory = Vec::new();
    for i in 0..neural_network.neuronsSize[layer_index] {
        if neural_network.sdNeuronsTypes[sd_index][i] == 2 {
            d_sd_memory.push(-1.0 * input.matrix[i][0]);
        }
    }

    let a = input.clone();
    let b = neural_network.SDMemory[sd_index].clone();
    let output = crate::matrix_math::matrixSubstAdd(&a, &b, 1);

    let mut indexD = 0;
    for i in 0..neural_network.neuronsSize[layer_index] {
        if neural_network.sdNeuronsTypes[sd_index][i] == 2 {
            neural_network.SDMemory[sd_index].matrix[i][0] = d_sd_memory[indexD];
            indexD += 1;
        }
    }

    for i in 0..neural_network.neuronsSize[layer_index] {
        if neural_network.sdNeuronsTypes[sd_index][i] == 1 {
            neural_network.SDMemory[sd_index].matrix[i][0] = output.matrix[i][0];
        }
    }

    input.matrix = output.matrix.clone();
    input.sizes = output.sizes.clone();
}

pub fn oneCalculation(neural_network: &mut NN, input: &mut Matrix, output: &mut Matrix) {
    let mut sd_index = 0;

    deNormalizationProcess(neural_network, input, 0);

    // Initial output matrix should allocate just in case
    for i in 0..(neural_network.layerNumber - 1) {
        let mut temp_out = crate::matrix_math::matrixMultiply(&neural_network.AW[i], input);

        let type_sub = 0;
        *input = crate::matrix_math::matrixSubstAdd(&temp_out, &neural_network.BW[i], type_sub);

        if let Some(formula) = neural_network.func_ptr {
            crate::matrix_math::matrixAllValuesFormula(input, formula);
        }

        if neural_network.layerType[i + 1] == 1 {
            let layer_index = i + 1;
            makeSDLayerAction(neural_network, input, sd_index, layer_index);
            sd_index += 1;
        }
    }

    output.matrix = input.matrix.clone();
    output.sizes = input.sizes.clone();

    deNormalizationProcess(neural_network, output, 1);
}
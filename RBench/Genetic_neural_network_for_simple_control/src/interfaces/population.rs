// population.rs
use crate::general_math::createRandomFloat;
#[derive(Default)]
/// Structure representing the input to create a population.
pub struct InputPop {
    pub rows: usize,
    pub cols: usize,
    pub s: [Vec<f32>; 2], // s[0] = max, s[1] = min
}
#[derive(Default)]
/// Structure representing the population.
pub struct Pop {
    pub rows: usize,
    pub cols: usize,
    pub pop: Vec<Vec<f32>>,
    pub s: [Vec<f32>; 2],
}
/// Clear/deallocate InputPop (in Rust usually handled by `Drop`, but shown for parity).
fn clearInputPop(input: &mut InputPop) {
    // Rust handles Drop
}

pub fn createInputPop(input_pop: &mut InputPop, max: &[f32], min: &[f32], size: &[i32]) {
    input_pop.rows = size[0] as usize;
    input_pop.cols = size[1] as usize;

    input_pop.s[0] = max[..input_pop.cols].to_vec();
    input_pop.s[1] = min[..input_pop.cols].to_vec();
}

fn alocatePopulation(input: &mut InputPop, population: &mut Pop) {
    population.cols = input.cols;
    population.rows = input.rows;

    population.pop = vec![vec![0.0; population.cols]; population.rows];

    population.s[0] = input.s[0].clone();
    population.s[1] = input.s[1].clone();
}

pub fn clearPopulation(population: &mut Pop) {
    // Rust handles Drop
}

pub fn createStructure(input: &mut InputPop, population: &mut Pop) {
    alocatePopulation(input, population);
    generateRandomPopulation(population);
}

pub fn generateRandomPopulation(population: &mut Pop) {
    for y in 0..population.rows {
        for i in 0..population.cols {
            population.pop[y][i] = createRandomFloat(population.s[1][i], population.s[0][i]);
        }
    }
}

pub fn placePartOfPop(pop: &mut Pop, source: &Pop, indexes: &[usize; 2]) {
    let mut global_index = 0;
    for i in indexes[0]..indexes[1] {
        if i < pop.pop.len() && global_index < source.pop.len() {
            pop.pop[i] = source.pop[global_index].clone();
            global_index += 1;
        }
    }
}
// genetic_operations.rs
use crate::population::{Pop, InputPop};
use crate::sort::quickSort;
use crate::general_math::createRandomFloat;
/// Creates a new input population structure from a given population.
/// Used internally by other selection functions.
fn create_input_pop_custom(input_pop: &mut InputPop, rows: i32, population: &Pop) {
    input_pop.cols = population.cols;
    input_pop.rows = rows as usize;

    input_pop.s[0] = population.s[0].clone();
    input_pop.s[1] = population.s[1].clone();
}

pub fn selbest(
    fit: &[f32],
    population: &Pop,
    new_population: &mut Pop,
    selects: &[i32],
    way: i32,
) {
    let mut rows = 0;
    for &s in selects {
        rows += s;
    }

    let mut result: Vec<i32> = (0..fit.len() as i32).collect();
    let mut fit_mut = fit.to_vec();
    quickSort(&mut fit_mut, &mut result, fit.len() as i32);

    let mut result_index = if way == 0 {
        fit.len() as i32 - 1
    } else {
        0
    };

    let mut input_pop = InputPop::default();
    create_input_pop_custom(&mut input_pop, rows, population);
    new_population.cols = input_pop.cols;
    new_population.rows = input_pop.rows;
    new_population.pop = vec![vec![0.0; new_population.cols]; new_population.rows];
    new_population.s[0] = input_pop.s[0].clone();
    new_population.s[1] = input_pop.s[1].clone();

    let mut global_index = 0;
    for &s in selects {
        for _ in 0..s {
            let src_idx = result[result_index as usize] as usize;
            new_population.pop[global_index] = population.pop[src_idx].clone();
            global_index += 1;
        }
        if way == 0 {
            result_index -= 1;
        } else {
            result_index += 1;
        }
    }
}

pub fn selrand(population: &mut Pop, new_population: &mut Pop, rows: i32) {
    let mut input_pop = InputPop::default();
    create_input_pop_custom(&mut input_pop, rows, population);
    new_population.cols = input_pop.cols;
    new_population.rows = input_pop.rows;
    new_population.pop = vec![vec![0.0; new_population.cols]; new_population.rows];
    new_population.s[0] = input_pop.s[0].clone();
    new_population.s[1] = input_pop.s[1].clone();

    use rand::Rng;
    let mut rng = rand::thread_rng();

    for i in 0..rows as usize {
        let index = rng.gen_range(0..population.rows);
        new_population.pop[i] = population.pop[index].clone();
    }
}

pub fn selturn(population: &Pop, fit: &[f32], new_population: &mut Pop, rows: i32) {
    let mut input_pop = InputPop::default();
    create_input_pop_custom(&mut input_pop, rows, population);
    new_population.cols = input_pop.cols;
    new_population.rows = input_pop.rows;
    new_population.pop = vec![vec![0.0; new_population.cols]; new_population.rows];
    new_population.s[0] = input_pop.s[0].clone();
    new_population.s[1] = input_pop.s[1].clone();

    use rand::Rng;
    let mut rng = rand::thread_rng();

    for i in 0..rows as usize {
        let j = rng.gen_range(0..population.rows);
        let k = rng.gen_range(0..population.rows);

        if j == k {
            new_population.pop[i] = population.pop[j].clone();
        } else if fit[j] <= fit[k] {
            new_population.pop[i] = population.pop[j].clone();
        } else {
            new_population.pop[i] = population.pop[k].clone();
        }
    }
}

pub fn crosov(population: &mut Pop, selects: &mut Vec<i32>, selects_length: i32) {
    let mut selects_mut = selects.clone();
    let mut sel_len = selects_length as usize;

    if sel_len % 2 != 0 {
        selects_mut.push(population.cols as i32);
        sel_len += 1;
    }

    for index in (0..population.rows - 1).step_by(2) {
        for i in (0..sel_len).step_by(2) {
            let start = selects_mut[i] as usize;
            let end = selects_mut[i + 1] as usize;

            for x in start..end {
                // Swap
                let temp = population.pop[index][x];
                population.pop[index][x] = population.pop[index + 1][x];
                population.pop[index + 1][x] = temp;
            }
        }
    }
}

pub fn mutx(population: &mut Pop, chance: f32) {
    use rand::Rng;
    let mut rng = rand::thread_rng();

    for x in 0..population.rows {
        for y in 0..population.cols {
            let random_float: f32 = rng.random();
            if random_float < chance {
                population.pop[x][y] = createRandomFloat(population.s[1][y], population.s[0][y]);
            }
        }
    }
}
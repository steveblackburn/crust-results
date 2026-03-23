use crate::population;
#[derive(Debug, Clone, Default)]
pub struct Matrix {
    pub matrix: Vec<Vec<f32>>,
    pub sizes: Vec<usize>,
}
impl Matrix {
    pub fn createMatrix(matrix: Matrix, sizes: Vec<usize>) -> Matrix {
        // C implementation takes empty allocate pointer and builds row vectors
        Matrix {
            matrix: vec![vec![0.0; sizes[1]]; sizes[0]],
            sizes: sizes.clone(),
        }
    }

    pub fn createMatrixFromPointer(input: &[f32], sizes: Vec<usize>) -> Matrix {
        let mut m = vec![vec![0.0; sizes[1]]; sizes[0]];
        let mut index = 0;
        for i in 0..sizes[0] {
            for j in 0..sizes[1] {
                if index < input.len() {
                    m[i][j] = input[index];
                    index += 1;
                }
            }
        }
        Matrix {
            matrix: m,
            sizes: sizes.clone(),
        }
    }

    pub fn matrixDelete(&mut self) {
        self.matrix.clear();
        self.sizes.clear();
    }

    pub fn matrixDeleteOnlyData(&mut self) {
        self.matrix.clear();
    }
}

pub fn matrixMultiply(a: &Matrix, b: &Matrix) -> Matrix {
    if a.sizes[1] != b.sizes[0] {
        panic!("Error: Sizes of matrixes are incorrect for multiplication");
    }

    let mut out_matrix = vec![vec![0.0; b.sizes[1]]; a.sizes[0]];

    for i in 0..a.sizes[0] {
        for j in 0..b.sizes[1] {
            let mut sum = 0.0;
            for k in 0..a.sizes[1] {
                sum += a.matrix[i][k] * b.matrix[k][j];
            }
            out_matrix[i][j] = sum;
        }
    }

    Matrix {
        matrix: out_matrix,
        sizes: vec![a.sizes[0], b.sizes[1]],
    }
}

pub fn fullCopyMatrix(a: &Matrix) -> Matrix {
    Matrix {
        matrix: a.matrix.clone(),
        sizes: a.sizes.clone(),
    }
}

pub fn matrixSubstAdd(a: &Matrix, b: &Matrix, operation: i32) -> Matrix {
    // operation: 0 - subs, 1 - add
    let mut out_matrix = vec![vec![0.0; a.sizes[1]]; a.sizes[0]];

    for i in 0..a.sizes[0] {
        for j in 0..a.sizes[1] {
            if operation == 0 {
                out_matrix[i][j] = a.matrix[i][j] - b.matrix[i][j];
            } else {
                out_matrix[i][j] = a.matrix[i][j] + b.matrix[i][j];
            }
        }
    }

    Matrix {
        matrix: out_matrix,
        sizes: a.sizes.clone(),
    }
}

pub fn matrixAllValuesFormula(a: &mut Matrix, formula: fn(f32) -> f32) -> Matrix {
    for i in 0..a.sizes[0] {
        for j in 0..a.sizes[1] {
            a.matrix[i][j] = formula(a.matrix[i][j]);
        }
    }
    a.clone()
}
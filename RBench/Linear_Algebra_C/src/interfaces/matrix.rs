use crate::interfaces::vector::Vector;
use crate::interfaces::utils::exclusive_or;

#[derive(Clone, Debug)]
pub struct Matrix {
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<f64>,
}

impl Matrix {
    pub fn new(data: &[f64], rows: usize, cols: usize) -> Matrix {
        assert_eq!(data.len(), rows * cols);
        Matrix { rows, cols, data: data.to_vec() }
    }

    pub fn zero(rows: usize, cols: usize) -> Matrix {
        Matrix { rows, cols, data: vec![0.0; rows * cols] }
    }

    pub fn identity(n: usize) -> Matrix {
        let mut m = Matrix::zero(n, n);
        for i in 0..n {
            m.data[i * n + i] = 1.0;
        }
        m
    }

    pub fn get(&self, i: usize, j: usize) -> f64 {
        assert!(i < self.rows && j < self.cols);
        self.data[i * self.cols + j]
    }

    pub fn set(&mut self, i: usize, j: usize, val: f64) {
        assert!(i < self.rows && j < self.cols);
        self.data[i * self.cols + j] = val;
    }

    pub fn fill(&mut self, val: f64) {
        for x in self.data.iter_mut() {
            *x = val;
        }
    }

    pub fn copy(&self) -> Matrix {
        self.clone()
    }

    pub fn flatten(&self) -> Vector {
        Vector { cols: self.rows * self.cols, data: self.data.clone() }
    }

    pub fn size(&self) -> usize {
        self.rows * self.cols
    }

    pub fn size_bytes(&self) -> usize {
        self.size() * std::mem::size_of::<f64>()
    }

    pub fn is_square(&self) -> bool {
        self.rows == self.cols
    }

    pub fn is_diagonal(&self) -> bool {
        if !self.is_square() { return false; }
        for i in 0..self.rows {
            for j in 0..self.cols {
                if i != j && self.get(i, j) != 0.0 {
                    return false;
                }
            }
        }
        true
    }

    pub fn is_up_tri(&self) -> bool {
        if !self.is_square() { return false; }
        for i in 0..self.rows {
            for j in 0..i {
                if self.get(i, j) != 0.0 {
                    return false;
                }
            }
        }
        true
    }

    pub fn is_lo_tri(&self) -> bool {
        if !self.is_square() { return false; }
        for i in 0..self.rows {
            for j in (i + 1)..self.cols {
                if self.get(i, j) != 0.0 {
                    return false;
                }
            }
        }
        true
    }

    pub fn is_triangular(&self) -> bool {
        exclusive_or(self.is_up_tri(), self.is_lo_tri())
    }

    pub fn is_symmetric(&self) -> bool {
        let t = self.transpose();
        self == &t
    }

    pub fn transpose(&self) -> Matrix {
        let mut t = Matrix::zero(self.cols, self.rows);
        for i in 0..self.rows {
            for j in 0..self.cols {
                t.set(j, i, self.get(i, j));
            }
        }
        t
    }

    pub fn trace(&self) -> f64 {
        assert!(self.is_square());
        let mut sum = 0.0;
        for i in 0..self.rows {
            sum += self.get(i, i);
        }
        sum
    }

    pub fn add(&self, other: &Matrix) -> Matrix {
        assert_eq!(self.rows, other.rows);
        assert_eq!(self.cols, other.cols);
        let mut sum = Matrix::zero(self.rows, self.cols);
        for i in 0..self.data.len() {
            sum.data[i] = self.data[i] + other.data[i];
        }
        sum
    }

    pub fn multiply(&self, other: &Matrix) -> Matrix {
        assert_eq!(self.cols, other.rows);
        let mut prod = Matrix::zero(self.rows, other.cols);
        for i in 0..self.rows {
            for j in 0..other.cols {
                let mut val = 0.0;
                for k in 0..self.cols {
                    val += self.get(i, k) * other.get(k, j);
                }
                prod.set(i, j, val);
            }
        }
        prod
    }

    pub fn scale(&self, s: f64) -> Matrix {
        let data = self.data.iter().map(|&x| x * s).collect();
        Matrix { rows: self.rows, cols: self.cols, data }
    }

    pub fn pow(&self, k: f64) -> Matrix {
        let data = self.data.iter().map(|&x| x.powf(k)).collect();
        Matrix { rows: self.rows, cols: self.cols, data }
    }

    pub fn sub_matrix(&self, eli_i: usize, eli_j: usize) -> Matrix {
        assert!(eli_i < self.rows && eli_j < self.cols);
        let mut data = Vec::new();
        for i in 0..self.rows {
            for j in 0..self.cols {
                if i != eli_i && j != eli_j {
                    data.push(self.get(i, j));
                }
            }
        }
        Matrix { rows: self.rows - 1, cols: self.cols - 1, data }
    }

    pub fn determinant(&self) -> f64 {
        assert!(self.is_square());
        match self.rows {
            1 => self.data[0],
            2 => (self.data[0] * self.data[3]) - (self.data[1] * self.data[2]),
            3 => {
                self.data[0] * ((self.data[4] * self.data[8]) - (self.data[5] * self.data[7])) -
                self.data[1] * ((self.data[3] * self.data[8]) - (self.data[5] * self.data[6])) +
                self.data[2] * ((self.data[3] * self.data[7]) - (self.data[4] * self.data[6]))
            }
            _ => {
                if self.is_triangular() {
                    let mut prod = 1.0;
                    for i in 0..self.rows {
                        prod *= self.get(i, i);
                    }
                    return prod;
                }
                let (swaps, l, u, _) = self.lu_decomposition();
                let det_l: f64 = (0..self.rows).map(|i| l.get(i, i)).product();
                let det_u: f64 = (0..self.rows).map(|i| u.get(i, i)).product();
                (-1.0_f64).powi(swaps - 1) * det_l * det_u
            }
        }
    }

    pub fn lu_decomposition(&self) -> (i32, Matrix, Matrix, Matrix) {
        assert!(self.is_square());
        let n = self.cols;
        let mut swaps = 0;
        let mut l = Matrix::zero(n, n);
        let mut u = Matrix::zero(n, n);
        let p = self.pivot_matrix(&mut swaps);
        let m2 = p.multiply(self);

        for j in 0..n {
            l.set(j, j, 1.0);
            for i in 0..(j + 1) {
                let mut sum_u = 0.0;
                for k in 0..i {
                    sum_u += u.get(k, j) * l.get(i, k);
                }
                u.set(i, j, m2.get(i, j) - sum_u);
            }
            for i in j..n {
                let mut sum_l = 0.0;
                for k in 0..j {
                    sum_l += u.get(k, j) * l.get(i, k);
                }
                l.set(i, j, (m2.get(i, j) - sum_l) / u.get(j, j));
            }
        }
        (swaps, l, u, p)
    }

    pub fn pivot_matrix(&self, swaps: &mut i32) -> Matrix {
        assert!(self.is_square());
        let n = self.cols;
        let mut pivot = Matrix::identity(n);
        for i in 0..n {
            let mut max = self.get(i, i);
            let mut row = i;
            for j in i..n {
                if self.get(j, i) > max {
                    max = self.get(j, i);
                    row = j;
                }
            }
            if i != row {
                for j in 0..n {
                    let temp = pivot.get(i, j);
                    pivot.set(i, j, pivot.get(row, j));
                    pivot.set(row, j, temp);
                }
                *swaps += 1;
            }
        }
        pivot
    }

    pub fn inverse(&self) -> Matrix {
        let det = self.determinant();
        assert_ne!(det, 0.0, "Inverting non-invertible matrix!");
        let adj = self.adjugate();
        adj.scale(1.0 / det)
    }

    pub fn adjugate(&self) -> Matrix {
        let mm = self.matrix_minor();
        let sign = Matrix::sign_matrix(self.rows, self.cols);
        mm.multiply(&sign)
    }

    pub fn matrix_minor(&self) -> Matrix {
        let mut mm = Matrix::zero(self.rows, self.cols);
        for i in 0..self.rows {
            for j in 0..self.cols {
                let sub = self.sub_matrix(i, j);
                mm.set(i, j, sub.determinant());
            }
        }
        mm
    }

    pub fn sign_matrix(rows: usize, cols: usize) -> Matrix {
        let mut sm = Matrix::zero(rows, cols);
        for i in 0..rows {
            for j in 0..cols {
                let s = if ((i * cols + j) + 1) % 2 == 1 { 1.0 } else { -1.0 };
                sm.set(i, j, s);
            }
        }
        sm
    }

    pub fn scale_n_space(&self, k: f64) -> Matrix {
        assert!(self.is_square());
        let mut n = Matrix::zero(self.cols, self.cols);
        for i in 0..self.cols {
            n.set(i, i, k);
        }
        self.multiply(&n)
    }

    pub fn reflect_axis_2d(&self, axis: i32) -> Matrix {
        assert!(self.is_square() && self.cols == 2);
        let mut n = Matrix::zero(2, 2);
        n.set(0, 0, if axis != 0 { 1.0 } else { -1.0 });
        n.set(1, 1, if axis != 0 { -1.0 } else { 1.0 });
        self.multiply(&n)
    }

    pub fn reflect_axis_3d(&self, axis: i32) -> Matrix {
        assert!(self.is_square() && self.cols == 3 && axis >= 0 && axis <= 2);
        let mut n = Matrix::identity(3);
        match axis {
            0 => n.set(2, 2, -1.0), // XY plane (modifying Z)
            1 => n.set(1, 1, -1.0), // XZ plane (modifying Y)
            2 => n.set(0, 0, -1.0), // YZ plane (modifying X)
            _ => unreachable!(),
        }
        self.multiply(&n)
    }

    pub fn orth_proj_2d(&self, axis: usize) -> Matrix {
        assert!(self.is_square() && self.cols == 2);
        let mut n = Matrix::zero(2, 2);
        n.set(axis, axis, 1.0);
        self.multiply(&n)
    }

    pub fn orth_proj_3d(&self, axis: usize) -> Matrix {
        assert!(self.is_square() && self.cols == 3);
        let mut n = Matrix::zero(3, 3);
        match axis {
            0 => { n.set(0, 0, 1.0); n.set(1, 1, 1.0); } // XY
            1 => { n.set(0, 0, 1.0); n.set(2, 2, 1.0); } // XZ
            2 => { n.set(1, 1, 1.0); n.set(2, 2, 1.0); } // YZ
            _ => unreachable!(),
        }
        self.multiply(&n)
    }

    pub fn shear_2d(&self, k: f64, axis: i32) -> Matrix {
        assert!(self.is_square() && self.cols == 2);
        let mut n = Matrix::zero(2, 2);
        n.set(0, 0, 1.0);
        n.set(0, 1, if axis != 0 { k } else { 0.0 });
        n.set(1, 0, if axis != 0 { 0.0 } else { k });
        n.set(1, 1, 1.0);
        self.multiply(&n)
    }

    pub fn rotate_3d(&self, theta: f64, axis: i32) -> Matrix {
        assert!(self.is_square() && self.cols == 3);
        let mut n = Matrix::zero(3, 3);
        let cos_t = theta.cos();
        let sin_t = theta.sin();
        match axis {
            0 => { // X
                n.set(0, 0, 1.0);
                n.set(1, 1, cos_t); n.set(1, 2, -sin_t);
                n.set(2, 1, sin_t); n.set(2, 2, cos_t);
            }
            1 => { // Y
                n.set(0, 0, cos_t); n.set(0, 2, sin_t);
                n.set(1, 1, 1.0);
                n.set(2, 0, -sin_t); n.set(2, 2, cos_t);
            }
            2 => { // Z
                n.set(0, 0, cos_t); n.set(0, 1, -sin_t);
                n.set(1, 0, sin_t); n.set(1, 1, cos_t);
                n.set(2, 2, 1.0);
            }
            _ => unreachable!(),
        }
        self.multiply(&n)
    }
}

impl PartialEq for Matrix {
    fn eq(&self, other: &Self) -> bool {
        if self.rows != other.rows || self.cols != other.cols { return false; }
        self.data == other.data
    }
}
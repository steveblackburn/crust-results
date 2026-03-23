#[derive(Clone, Debug)]
pub struct Vector {
    pub cols: usize,
    pub data: Vec<f64>,
}

impl Vector {
    pub fn new(data: &[f64]) -> Vector {
        Vector { cols: data.len(), data: data.to_vec() }
    }

    pub fn zero(cols: usize) -> Vector {
        Vector { cols, data: vec![0.0; cols] }
    }

    pub fn size(&self) -> usize {
        self.cols
    }

    pub fn size_bytes(&self) -> usize {
        self.cols * std::mem::size_of::<f64>()
    }

    pub fn set(&mut self, i: usize, s: f64) {
        self.data[i] = s;
    }

    pub fn get(&self, i: usize) -> f64 {
        self.data[i]
    }

    pub fn magnitude(&self) -> f64 {
        let sum: f64 = self.data.iter().map(|&x| x * x).sum();
        sum.sqrt()
    }

    pub fn is_unit(&self) -> bool {
        self.magnitude() == 1.0
    }

    pub fn dot_product(&self, other: &Vector) -> f64 {
        assert_eq!(self.cols, other.cols);
        self.data.iter().zip(other.data.iter()).map(|(&a, &b)| a * b).sum()
    }

    pub fn cross_product(&self, other: &Vector) -> Vector {
        assert_eq!(self.cols, 3);
        assert_eq!(other.cols, 3);
        let mut data = vec![0.0; 3];
        data[0] = self.data[1] * other.data[2] - self.data[2] * other.data[1];
        data[1] = self.data[0] * other.data[2] - self.data[2] * other.data[0];
        data[2] = self.data[0] * other.data[1] - self.data[1] * other.data[0];
        Vector { cols: 3, data }
    }

    pub fn distance(&self, other: &Vector) -> f64 {
        assert_eq!(self.cols, other.cols);
        let sum: f64 = self.data.iter().zip(other.data.iter()).map(|(&a, &b)| (b - a) * (b - a)).sum();
        sum.sqrt()
    }

    pub fn add(&self, other: &Vector) -> Vector {
        assert_eq!(self.cols, other.cols);
        let data: Vec<f64> = self.data.iter().zip(other.data.iter()).map(|(&a, &b)| a + b).collect();
        Vector { cols: self.cols, data }
    }

    pub fn scale(&self, s: f64) -> Vector {
        let data = self.data.iter().map(|&x| x * s).collect();
        Vector { cols: self.cols, data }
    }

    pub fn pow(&self, k: f64) -> Vector {
        let data = self.data.iter().map(|&x| x.powf(k)).collect();
        Vector { cols: self.cols, data }
    }
}

impl PartialEq for Vector {
    fn eq(&self, other: &Self) -> bool {
        if self.cols != other.cols { return false; }
        self.data == other.data
    }
}
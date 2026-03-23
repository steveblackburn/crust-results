use Math_Library_in_C::interfaces::castom_math::*;

macro_rules! assert_tol {
    ($a:expr, $b:expr) => {
        let a_val: f64 = $a;
        let b_val: f64 = $b;
        let diff = (a_val - b_val).abs();
        let max = a_val.abs().max(b_val.abs());
        let tol = if max > 1.0 { 1e-6 * max } else { 1e-6 };
        if diff > tol {
            panic!("Assertion failed: {} != {} (diff = {}) within tol", a_val, b_val, diff);
        }
    };
}

fn main() {
    test_abs();
    test_fabs();
    test_pow();
    test_log();
    test_exp();
    test_sqrt();
    test_ceil_floor_trunc();
    test_fmod();
    test_asin_acos_atan();
    test_sin_cos_tan();
    println!("ALL TESTS PASSED");
}

fn test_abs() {
    println!("Testing castom_abs...");
    for i in -1000_i32..=1000_i32 {
        assert_eq!(i.abs(), castom_abs(i));
    }
}

fn test_fabs() {
    println!("Testing castom_fabs...");
    let mut i: f64 = -1000.0;
    while i <= 1000.0 {
        assert_tol!(i.abs(), castom_fabs(i));
        i += 0.1;
    }
}

fn test_pow() {
    println!("Testing castom_pow...");
    let mut i: f64 = 0.5;
    while i <= 5.0 {
        let mut j: f64 = 1.0;
        while j <= 9.0 {
            assert_tol!(i.powf(j), castom_pow(i, j));
            j += 0.5;
        }
        i += 0.5;
    }
    assert_tol!(1.0_f64.powf(1.0), castom_pow(1.0, 1.0));
    assert_tol!(3.0_f64.powf(0.0), castom_pow(3.0, 0.0));
    assert_tol!(3.0_f64.powf(2.0), castom_pow(3.0, 2.0));
    assert_tol!(3.123_f64.powf(4.0), castom_pow(3.123, 4.0));
}

fn test_log() {
    println!("Testing castom_log...");
    let mut i: f64 = 0.1;
    while i < 100.0 {
        assert_tol!(i.ln(), castom_log(i));
        i += 0.1;
    }
}

fn test_exp() {
    println!("Testing castom_exp...");
    let mut j: f64 = -20.0;
    while j <= 50.0 {
        assert_tol!(j.exp(), castom_exp(j));
        j += 0.6;
    }
}

fn test_sqrt() {
    println!("Testing castom_sqrt...");
    let mut j: f64 = 0.1;
    while j <= 1200.0 {
        assert_tol!(j.sqrt(), castom_sqrt(j));
        j += 0.5;
    }
    assert!(castom_sqrt(-2.0).is_nan());
}

fn test_ceil_floor_trunc() {
    println!("Testing castom_ceil/floor/trunc...");
    assert_eq!(1.000001_f64.ceil(), castom_ceil(1.000001));
    assert_eq!(1.000001_f64.floor(), castom_floor(1.000001));
    assert_eq!(1.000001_f64.trunc(), castom_trunc(1.000001));

    assert_eq!((-1.1_f64).floor(), castom_floor(-1.1));
}

fn test_fmod() {
    println!("Testing castom_fmod...");
    assert_tol!(10.5 % -3.0, castom_fmod(10.5, -3.0));
    assert_tol!(-8.1 % 4.0, castom_fmod(-8.1, 4.0));
}

fn test_asin_acos_atan() {
    println!("Testing inverse trig...");
    let mut j: f64 = -0.99;
    while j <= 0.99 {
        assert_tol!(j.asin(), castom_asin(j));
        assert_tol!(j.acos(), castom_acos(j));
        j += 0.01;
    }
    let mut j2: f64 = -100.0;
    while j2 < 100.0 {
        assert_tol!(j2.atan(), castom_atan(j2));
        j2 += 0.1;
    }
}

fn test_sin_cos_tan() {
    println!("Testing trig...");
    let mut j: f64 = -10.0;
    while j <= 10.0 {
        assert_tol!(j.sin(), castom_sin(j));
        assert_tol!(j.cos(), castom_cos(j));
        assert_tol!(j.tan(), castom_tan(j));
        j += 0.05;
    }
}

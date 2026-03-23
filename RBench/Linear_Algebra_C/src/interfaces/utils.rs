pub fn exclusive_or(a: bool, b: bool) -> bool {
    (a || b) && !(a && b)
}

pub fn roundn(val: f64, n: u32) -> f64 {
    assert!(n > 0);
    let x = 10.0_f64.powi(n as i32);
    (val * x).round() / x
}
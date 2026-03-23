pub const S21_M_PI: f64 = 3.14159265358979323846;
pub const S21_M_E: f64 = 2.7182818284590452354;
pub const EPS_10: f64 = 1e-10;

pub fn castom_abs(x: i32) -> i32 {
    x.abs()
}

pub fn castom_fabs(x: f64) -> f64 {
    x.abs()
}

pub fn castom_asin(x: f64) -> f64 {
    let mut term = x;
    let mut sum = f64::NAN;
    if -1.0 < x && x < 1.0 {
        sum = term;
        let x2 = x * x;
        let mut k = 1.0;
        while castom_fabs(term) > EPS_10 {
            term *= x2 * k / (k + 1.0);
            sum += term / (k + 2.0);
            k += 2.0;
        }
    } else if x == 1.0 {
        sum = S21_M_PI / 2.0;
    } else if x == -1.0 {
        sum = -S21_M_PI / 2.0;
    }
    sum
}

pub fn castom_acos(x: f64) -> f64 {
    S21_M_PI / 2.0 - castom_asin(x)
}

pub fn castom_sqrt(x: f64) -> f64 {
    if x.is_nan() || x < 0.0 { return f64::NAN; }
    let mut sqrt = x / 2.0;
    let mut temp = 0.0;
    while sqrt != temp {
        temp = sqrt;
        if temp == 0.0 { break; }
        sqrt = (x / temp + temp) / 2.0;
    }
    sqrt
}

pub fn castom_atan(x: f64) -> f64 {
    castom_asin(x / castom_sqrt(1.0 + x * x))
}

pub fn castom_fmod(x: f64, y: f64) -> f64 {
    x - castom_trunc(x / y) * y
}

pub fn castom_ceil(x: f64) -> f64 {
    x.ceil()
}

pub fn castom_floor(x: f64) -> f64 {
    x.floor()
}

pub fn castom_trunc(x: f64) -> f64 {
    x.trunc()
}

pub fn castom_cos(x: f64) -> f64 {
    let x_mod = castom_fmod(x, 2.0 * S21_M_PI);
    let mut t_s = 0.0;
    let mut last = 1.0;
    let mut k = 1.0;
    while castom_fabs(last) > EPS_10 {
        t_s += last;
        last *= -x_mod * x_mod / (2.0 * k - 1.0) / (2.0 * k);
        k += 1.0;
    }
    t_s
}

pub fn castom_sin(x: f64) -> f64 {
    let x_mod = castom_fmod(x, 2.0 * S21_M_PI);
    let mut sum = 0.0;
    for i in 0..=20 {
        let mut fa = 1.0;
        let mut pow = 1.0;
        for j in 1..=(2 * i + 1) {
            fa *= j as f64;
            pow *= x_mod;
        }
        let sign = if i % 2 == 1 { -1.0 } else { 1.0 };
        sum += (sign / fa) * pow;
    }
    sum
}

pub fn castom_exp(x: f64) -> f64 {
    let mut sum = 1.0;
    let mut cur = 1.0;
    let mut n = 1;
    while castom_fabs(cur) > EPS_10 {
        cur *= x / n as f64;
        sum += cur;
        n += 1;
    }
    sum
}

pub fn castom_log(x: f64) -> f64 {
    let mut a = 0.0;
    let mut b = 0.0;
    if x > 0.0 {
        let mut c = if x < 1.0 { 1.0 / x } else { x };
        while { c /= S21_M_E; c > 1.0 } {
            a += 1.0;
        }
        let mut c_term = 1.0 / (c * S21_M_E - 1.0);
        c_term = c_term + c_term + 1.0;
        let f = c_term * c_term;
        let mut d = 1.0;
        c_term /= 2.0;
        while {
            let e = b;
            b += 1.0 / (d * c_term);
            castom_fabs(b - e) > 0.0
        } {
            d += 2.0;
            c_term *= f;
        }
    } else {
        return f64::NEG_INFINITY; // Wait, C code is (x==0)/0. which is infinity or nan depends on float signedness layout
    }
    if x < 1.0 { -(a + b) } else { a + b }
}

pub fn castom_pow(base: f64, exp: f64) -> f64 {
    if base == 0.0 && exp != 0.0 {
        return 0.0;
    } else if exp < 0.0 {
        return castom_pow(1.0 / base, -exp);
    } else if base < 0.0 && exp != exp.trunc() {
        return f64::NAN;
    } else if exp == 0.0 {
        return 1.0;
    } else {
        let mut flag = 1.0;
        if base < 0.0 && (exp.trunc() as i64) % 2 == 1 {
            flag = -1.0;
        }
        let mut abs_base = base.abs();
        let div = exp.trunc() as i64;
        let mut integer_part = 1.0;
        for _ in 0..div {
            integer_part *= abs_base;
        }
        let result = integer_part * castom_exp((exp - div as f64) * castom_log(abs_base)) * flag;
        result
    }
}

pub fn castom_tan(x: f64) -> f64 {
    if x == 0.0 { 0.0 } else { castom_sin(x) / castom_cos(x) }
}
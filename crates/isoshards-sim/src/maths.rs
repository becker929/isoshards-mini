//! Sine, cosine and distance, made from plain arithmetic only. The built-in ones may differ in the
//! last digit between a browser and a computer, and then a recorded game would not replay.
//! Use these in the rules, never `x.sin()`, `x.hypot(y)` and the like. (`sqrt` is exact everywhere.)

use core::f64::consts::{FRAC_PI_2, PI, TAU};

pub fn sin(x: f64) -> f64 {
    let mut r = x - TAU * (x / TAU).round();
    if r > FRAC_PI_2 {
        r = PI - r;
    } else if r < -FRAC_PI_2 {
        r = -PI - r;
    }
    let q = r * r;
    let (mut term, mut sum) = (r, r);
    for n in 1..10 {
        let k = f64::from(2 * n);
        term *= -q / (k * (k + 1.0));
        sum += term;
    }
    sum
}

pub fn cos(x: f64) -> f64 {
    sin(x + FRAC_PI_2)
}

pub fn hypot(x: f64, y: f64) -> f64 {
    (x * x + y * y).sqrt()
}

#[cfg(test)]
mod tests {
    #[test]
    fn close_to_the_built_in_ones() {
        for i in -20000..20000 {
            let x = f64::from(i) * 0.137;
            assert!((super::sin(x) - x.sin()).abs() < 1e-11, "sin {x}");
            assert!((super::cos(x) - x.cos()).abs() < 1e-11, "cos {x}");
        }
        assert_eq!(super::hypot(3.0, -4.0), 5.0);
    }

    #[test]
    fn the_rules_use_no_others() {
        let src = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
        for f in std::fs::read_dir(src).unwrap().map(|f| f.unwrap().path()) {
            let code = std::fs::read_to_string(&f).unwrap();
            if f.ends_with("maths.rs") {
                continue;
            }
            for name in ["sin", "cos", "tan", "sin_cos", "atan2", "hypot", "exp", "ln", "powf", "powi", "cbrt", "mul_add"] {
                assert!(!code.contains(&format!(".{name}(")), "{}: use maths.rs, not .{name}()", f.display());
            }
        }
    }
}

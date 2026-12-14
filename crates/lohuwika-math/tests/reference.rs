// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! R1: error against correctly rounded reference values from
//! `scripts/math_reference.py` (data in `tests/data/reference.txt`).

const DATA: &str = include_str!("data/reference.txt");
const MIN_VALUES: usize = 300;

/// Distance in representable doubles (0 = same bits, 1 = neighbour).
fn ulp_distance(a: f64, b: f64) -> u64 {
    fn ordered(x: f64) -> i128 {
        let b = x.to_bits();
        if b >> 63 == 0 {
            i128::from(b)
        } else {
            -i128::from(b & (u64::MAX >> 1))
        }
    }
    if a.is_nan() || b.is_nan() {
        return u64::MAX;
    }
    u64::try_from((ordered(a) - ordered(b)).abs()).unwrap_or(u64::MAX)
}

fn parse_hex(s: &str, line: &str) -> f64 {
    match u64::from_str_radix(s, 16) {
        Ok(b) => f64::from_bits(b),
        Err(e) => panic!("bad reference line {line:?}: {e}"),
    }
}

fn check(name: &str, max_ulp: u64, f: &dyn Fn(f64, f64) -> f64) {
    let mut count = 0;
    let mut failures = Vec::new();
    for line in DATA.lines() {
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        assert_eq!(parts.len(), 4, "bad reference line {line:?}");
        if parts[0] != name {
            continue;
        }
        let x = parse_hex(parts[1], line);
        let y = if parts[2] == "-" {
            0.0
        } else {
            parse_hex(parts[2], line)
        };
        let expected = parse_hex(parts[3], line);
        let got = f(x, y);
        let d = ulp_distance(got, expected);
        count += 1;
        if d > max_ulp {
            let input = if parts[2] == "-" {
                format!("{x:e}")
            } else {
                format!("{x:e}, {y:e}")
            };
            failures.push(format!(
                "{name}({input}) = {got:e} ({:016x}), expected {expected:e} ({:016x}), {d} ulp > {max_ulp}",
                got.to_bits(),
                expected.to_bits()
            ));
        }
    }
    assert!(
        count >= MIN_VALUES,
        "{name}: only {count} reference values, need {MIN_VALUES}"
    );
    assert!(
        failures.is_empty(),
        "{name}: {} of {count} values over the limit:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn exp_within_1_ulp() {
    check("exp", 1, &|x, _| lohuwika_math::exp(x));
}

#[test]
fn ln_within_1_ulp() {
    check("ln", 1, &|x, _| lohuwika_math::ln(x));
}

#[test]
fn ln_1p_within_1_ulp() {
    check("ln_1p", 1, &|x, _| lohuwika_math::ln_1p(x));
}

#[test]
fn powf_within_1_ulp() {
    check("powf", 1, &lohuwika_math::powf);
}

#[test]
fn sin_within_1_ulp() {
    check("sin", 1, &|x, _| lohuwika_math::sin(x));
}

#[test]
fn cos_within_1_ulp() {
    check("cos", 1, &|x, _| lohuwika_math::cos(x));
}

#[test]
fn atan_within_2_ulp() {
    check("atan", 2, &|x, _| lohuwika_math::atan(x));
}

#[test]
fn tanh_within_2_ulp() {
    check("tanh", 2, &|x, _| lohuwika_math::tanh(x));
}

#[test]
fn sinh_within_2_ulp() {
    check("sinh", 2, &|x, _| lohuwika_math::sinh(x));
}

#[test]
fn cosh_within_2_ulp() {
    check("cosh", 2, &|x, _| lohuwika_math::cosh(x));
}

#[test]
fn cbrt_within_2_ulp() {
    check("cbrt", 2, &|x, _| lohuwika_math::cbrt(x));
}

#[test]
fn ulp_distance_counts_neighbours() {
    assert_eq!(ulp_distance(1.0, 1.0), 0);
    assert_eq!(ulp_distance(1.0, f64::from_bits(1.0f64.to_bits() + 1)), 1);
    assert_eq!(ulp_distance(0.0, -0.0), 0);
    assert_eq!(ulp_distance(f64::from_bits(1), -f64::from_bits(1)), 2);
    assert_eq!(ulp_distance(f64::NAN, 1.0), u64::MAX);
}

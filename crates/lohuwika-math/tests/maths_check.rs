// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! LoHuWiKa#009 R5: `engine-golden/maths_check.csv` holds the results of the C++ golden
//! generator for 11000 inputs (1000 per function), computed through its maths routing to
//! lohuwika-math. Every line must equal `lohuwika_math` here bit for bit, so the golden data were
//! made with the same maths as the Rust engine. A NaN result is stored as `7ff8000000000000`.

use std::path::Path;

fn bits(d: f64) -> u64 {
    if d.is_nan() {
        0x7ff8_0000_0000_0000
    } else {
        d.to_bits()
    }
}

fn hex(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).expect("hex bits"))
}

/// Result of `function` in lohuwika-math, `None` for an unknown name.
fn eval(function: &str, x: f64, y: f64) -> Option<f64> {
    Some(match function {
        "exp" => lohuwika_math::exp(x),
        "log" => lohuwika_math::ln(x),
        "log1p" => lohuwika_math::ln_1p(x),
        "sin" => lohuwika_math::sin(x),
        "cos" => lohuwika_math::cos(x),
        "atan" => lohuwika_math::atan(x),
        "tanh" => lohuwika_math::tanh(x),
        "sinh" => lohuwika_math::sinh(x),
        "cosh" => lohuwika_math::cosh(x),
        "cbrt" => lohuwika_math::cbrt(x),
        "pow" => lohuwika_math::powf(x, y),
        _ => return None,
    })
}

/// Checks the lines of a check file; returns the number of lines or the first problem.
fn check(text: &str) -> Result<usize, String> {
    let mut lines = text.lines();
    if lines.next() != Some("function,x,y,result") {
        return Err("bad header".into());
    }
    let mut n = 0;
    for (i, line) in lines.enumerate() {
        let f: Vec<&str> = line.split(',').collect();
        if f.len() != 4 {
            return Err(format!("line {}: {} fields", i + 2, f.len()));
        }
        let x = hex(f[1]);
        let y = if f[2].is_empty() { 0.0 } else { hex(f[2]) };
        let want = u64::from_str_radix(f[3], 16).expect("hex bits");
        let got =
            eval(f[0], x, y).ok_or_else(|| format!("line {}: unknown function {}", i + 2, f[0]))?;
        if bits(got) != want {
            return Err(format!(
                "maths mismatch: {} {x:e} cpp {want:016x} rust {:016x}",
                f[0],
                bits(got)
            ));
        }
        n += 1;
    }
    Ok(n)
}

#[test]
fn golden_generator_maths_equal_lohuwika_math() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine-golden/maths_check.csv");
    let text = std::fs::read_to_string(&path).expect("engine-golden/maths_check.csv");
    assert_eq!(check(&text), Ok(11_000));
    for f in [
        "exp", "log", "log1p", "sin", "cos", "atan", "tanh", "sinh", "cosh", "cbrt", "pow",
    ] {
        let count = text
            .lines()
            .filter(|l| l.split(',').next() == Some(f))
            .count();
        assert_eq!(count, 1000, "{f}");
    }
}

#[test]
fn changed_result_bit_is_reported() {
    // exp(0) = 1.0 is 3ff0000000000000; one bit more must fail.
    let text = "function,x,y,result\nexp,0000000000000000,,3ff0000000000001\n";
    let err = check(text).expect_err("changed bit");
    assert!(err.starts_with("maths mismatch: exp"), "{err}");
    assert_eq!(
        check("function,x,y,result\nexp,0000000000000000,,3ff0000000000000\n"),
        Ok(1)
    );
}

#[test]
fn unknown_function_and_bad_header_are_reported() {
    let err = check("function,x,y,result\nexpm1,0000000000000000,,0\n").expect_err("unknown");
    assert!(err.contains("unknown function expm1"), "{err}");
    assert_eq!(check("x\n"), Err("bad header".into()));
}

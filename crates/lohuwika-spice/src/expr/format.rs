// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! `printf("%.17g")`-compatible formatting of numbers in expression text.

/// Format `v` like C `printf("%.17g", v)`: 17 significant digits, trailing zeros removed,
/// exponential form outside `1e-4 <= |v| < 1e17`.
///
/// ```
/// use lohuwika_spice::expr::fmt_g17;
/// assert_eq!(fmt_g17(0.5), "0.5");
/// assert_eq!(fmt_g17(1e20), "1e+20");
/// assert_eq!(fmt_g17(100.0), "100");
/// ```
pub fn fmt_g17(v: f64) -> String {
    if v.is_nan() {
        return if v.is_sign_negative() { "-nan" } else { "nan" }.to_owned();
    }
    if v.is_infinite() {
        return if v < 0.0 { "-inf" } else { "inf" }.to_owned();
    }
    if v == 0.0 {
        return if v.is_sign_negative() { "-0" } else { "0" }.to_owned();
    }
    // Exponent after rounding to 17 significant digits (as %e does).
    let sci = format!("{v:.16e}");
    let (mant, exp) = match sci.split_once('e') {
        Some(p) => p,
        None => return sci,
    };
    let x: i32 = exp.parse().unwrap_or(0);
    if !(-4..17).contains(&x) {
        let m = strip_zeros(mant);
        let sign = if x < 0 { '-' } else { '+' };
        return format!("{m}e{sign}{:02}", x.unsigned_abs());
    }
    let prec = (16 - x) as usize;
    strip_zeros(&format!("{v:.prec$}")).to_owned()
}

/// Remove trailing zeros after a decimal point, and the point itself if nothing follows.
fn strip_zeros(s: &str) -> String {
    if !s.contains('.') {
        return s.to_owned();
    }
    s.trim_end_matches('0').trim_end_matches('.').to_owned()
}

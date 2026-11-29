// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors
//! CSV output of `mspice run`: numbers are written with C's `%.10g`.

use std::io::{self, Write};

use mspice_core::sim::circuit::SimResult;

/// Significant digits of the CSV numbers (C `%.10g`).
const PRECISION: i32 = 10;

/// C `printf("%.10g", v)`: exponent form when the decimal exponent is below -4 or at least
/// 10, trailing zeros removed, `inf`, `-inf`, `nan` and signed zero as in C.
///
/// ```
/// use mspice_cli::format_g10;
/// assert_eq!(format_g10(0.001), "0.001");
/// assert_eq!(format_g10(1e-5), "1e-05");
/// assert_eq!(format_g10(1.0 / 3.0), "0.3333333333");
/// assert_eq!(format_g10(-2.5e12), "-2.5e+12");
/// ```
#[must_use]
pub fn format_g10(v: f64) -> String {
    if v.is_nan() {
        return if v.is_sign_negative() { "-nan" } else { "nan" }.to_owned();
    }
    if v.is_infinite() {
        return if v < 0.0 { "-inf" } else { "inf" }.to_owned();
    }
    if v == 0.0 {
        return if v.is_sign_negative() { "-0" } else { "0" }.to_owned();
    }
    // The exponent after rounding to PRECISION digits decides the notation.
    let sci = format!("{:.*e}", (PRECISION - 1) as usize, v);
    let Some((mantissa, exp)) = sci.split_once('e') else {
        return sci;
    };
    let x: i32 = exp.parse().unwrap_or(0);
    if !(-4..PRECISION).contains(&x) {
        let sign = if x < 0 { '-' } else { '+' };
        return format!("{}e{sign}{:02}", strip_zeros(mantissa), x.abs());
    }
    let decimals = (PRECISION - 1 - x) as usize;
    strip_zeros(&format!("{v:.decimals$}"))
}

/// Remove trailing zeros of a decimal fraction, and the point when nothing follows it.
fn strip_zeros(s: &str) -> String {
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_owned()
    } else {
        s.to_owned()
    }
}

/// Write the result as CSV: `time`, the node voltages (without ground), then the probed
/// currents. Samples before `start` are skipped.
///
/// # Errors
/// Any error of the writer.
pub fn write_csv(r: &SimResult, start: f64, out: &mut dyn Write) -> io::Result<()> {
    let mut header = String::from("time");
    for name in r.nodes.iter().skip(1) {
        header.push_str(&format!(",v({name})"));
    }
    for c in &r.currents {
        header.push(',');
        header.push_str(c);
    }
    header.push('\n');
    out.write_all(header.as_bytes())?;
    let mut line = String::new();
    for s in &r.samples {
        if s.time < start {
            continue;
        }
        line.clear();
        line.push_str(&format_g10(s.time));
        for v in s.volts.iter().skip(1) {
            line.push(',');
            line.push_str(&format_g10(*v));
        }
        for a in &s.amps {
            line.push(',');
            line.push_str(&format_g10(*a));
        }
        line.push('\n');
        out.write_all(line.as_bytes())?;
    }
    Ok(())
}

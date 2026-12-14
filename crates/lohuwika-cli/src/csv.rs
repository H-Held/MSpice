// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! CSV output of `lohuwika run`: numbers are written with C's `%.10g`.

use std::fmt::{self, Write as _};
use std::io::{self, Write};

use lohuwika_core::sim::circuit::SimResult;

/// Significant digits of the CSV numbers (C `%.10g`).
const PRECISION: i32 = 10;

/// Stack buffer for the intermediate formatting of one number (no heap allocation).
struct Scratch {
    data: [u8; 64],
    len: usize,
}

impl Scratch {
    fn new() -> Self {
        Self {
            data: [0; 64],
            len: 0,
        }
    }

    fn as_str(&self) -> &str {
        // Only ASCII is ever written (numbers and punctuation of `format!`).
        std::str::from_utf8(&self.data[..self.len]).unwrap_or("")
    }
}

impl fmt::Write for Scratch {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let bytes = s.as_bytes();
        let room = self.data.len() - self.len;
        let take = bytes.len().min(room);
        self.data[self.len..self.len + take].copy_from_slice(&bytes[..take]);
        self.len += take;
        Ok(())
    }
}

/// Append C `printf("%.10g", v)` to `out`: exponent form when the decimal exponent is below
/// -4 or at least 10, trailing zeros removed, `inf`, `-inf`, `nan` and signed zero as in C.
pub fn push_g10(out: &mut String, v: f64) {
    push_g(out, v, PRECISION);
}

/// C `printf("%.*g", precision, v)`; see [`push_g10`].
pub(crate) fn push_g(out: &mut String, v: f64, precision: i32) {
    if v.is_nan() {
        out.push_str(if v.is_sign_negative() { "-nan" } else { "nan" });
        return;
    }
    if v.is_infinite() {
        out.push_str(if v < 0.0 { "-inf" } else { "inf" });
        return;
    }
    if v == 0.0 {
        out.push_str(if v.is_sign_negative() { "-0" } else { "0" });
        return;
    }
    // The exponent after rounding to precision digits decides the notation.
    let mut sci = Scratch::new();
    // Writing to a fixed buffer cannot fail; the buffer is large enough for any f64.
    let _ = write!(sci, "{:.*e}", (precision - 1) as usize, v);
    let text = sci.as_str();
    let Some((mantissa, exp)) = text.split_once('e') else {
        out.push_str(text);
        return;
    };
    let x: i32 = exp.parse().unwrap_or(0);
    if !(-4..precision).contains(&x) {
        out.push_str(strip_zeros(mantissa));
        out.push('e');
        out.push(if x < 0 { '-' } else { '+' });
        let digits = x.unsigned_abs();
        if digits < 10 {
            out.push('0');
        }
        let _ = write!(out, "{digits}");
        return;
    }
    let decimals = (precision - 1 - x) as usize;
    let mut fixed = Scratch::new();
    let _ = write!(fixed, "{v:.decimals$}");
    out.push_str(strip_zeros(fixed.as_str()));
}

/// C `printf("%.10g", v)` as a new string (see [`push_g10`]).
///
/// ```
/// use lohuwika_cli::format_g10;
/// assert_eq!(format_g10(0.001), "0.001");
/// assert_eq!(format_g10(1e-5), "1e-05");
/// assert_eq!(format_g10(1.0 / 3.0), "0.3333333333");
/// assert_eq!(format_g10(-2.5e12), "-2.5e+12");
/// ```
#[must_use]
pub fn format_g10(v: f64) -> String {
    let mut s = String::new();
    push_g10(&mut s, v);
    s
}

/// Remove trailing zeros of a decimal fraction, and the point when nothing follows it.
fn strip_zeros(s: &str) -> &str {
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.')
    } else {
        s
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
        push_g10(&mut line, s.time);
        for v in s.volts.iter().skip(1) {
            line.push(',');
            push_g10(&mut line, *v);
        }
        for a in &s.amps {
            line.push(',');
            push_g10(&mut line, *a);
        }
        line.push('\n');
        out.write_all(line.as_bytes())?;
    }
    Ok(())
}

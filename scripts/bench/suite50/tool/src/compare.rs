// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Error of a waveform CSV against a reference CSV, streamed row by row.

use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

/// Amplitudes below this (V or A) count as this: a signal that is constant in the reference
/// has no amplitude of its own.
const AMPLITUDE_FLOOR: f64 = 1e-6;

/// Error of one signal, normalised to its peak-to-peak amplitude in the reference.
#[derive(Debug, Clone)]
pub struct SignalError {
    pub name: String,
    /// Time-weighted RMS of the difference.
    pub nrms: f64,
    /// Largest difference.
    pub peak: f64,
}

struct Rows {
    reader: BufReader<File>,
    line: String,
    path: String,
}

impl Rows {
    fn open(path: &Path) -> Result<(Vec<String>, Self), String> {
        let name = path.display().to_string();
        let file = File::open(path).map_err(|e| format!("{name}: {e}"))?;
        let mut reader = BufReader::with_capacity(1 << 20, file);
        let mut line = String::new();
        reader
            .read_line(&mut line)
            .map_err(|e| format!("{name}: {e}"))?;
        let header = line.trim_end().split(',').map(str::to_owned).collect();
        let rows = Self {
            reader,
            line,
            path: name,
        };
        Ok((header, rows))
    }

    /// Next row into `out`; `false` at the end.
    fn next(&mut self, out: &mut Vec<f64>) -> Result<bool, String> {
        self.line.clear();
        let n = self
            .reader
            .read_line(&mut self.line)
            .map_err(|e| format!("{}: {e}", self.path))?;
        if n == 0 {
            return Ok(false);
        }
        out.clear();
        for cell in self.line.trim_end().split(',') {
            let v: f64 = cell
                .parse()
                .map_err(|_| format!("{}: bad number '{cell}'", self.path))?;
            out.push(v);
        }
        Ok(true)
    }
}

/// Compare `test` with `reference` at every time of the reference; `test` is interpolated
/// linearly between its rows.
pub fn compare(test: &Path, reference: &Path) -> Result<Vec<SignalError>, String> {
    let (test_header, mut test_rows) = Rows::open(test)?;
    let (header, mut rows) = Rows::open(reference)?;
    if test_header != header {
        return Err(format!(
            "{}: other signals than the reference",
            test.display()
        ));
    }
    let n = header.len();
    let (mut a, mut b) = (Vec::new(), Vec::new());
    if !test_rows.next(&mut a)? {
        return Err(format!("{}: no samples", test.display()));
    }
    b.clone_from(&a);
    let mut more = true;
    let mut r = Vec::new();
    let mut sum = vec![0.0; n];
    let mut peak = vec![0.0_f64; n];
    let mut low = vec![f64::INFINITY; n];
    let mut high = vec![f64::NEG_INFINITY; n];
    let mut before = vec![0.0; n];
    let mut last_t = None;
    let mut span = 0.0;
    while rows.next(&mut r)? {
        let t = r[0];
        while more && b[0] < t {
            std::mem::swap(&mut a, &mut b);
            if !test_rows.next(&mut b)? {
                b.clone_from(&a);
                more = false;
            }
        }
        let f = if b[0] > a[0] {
            ((t - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let dt = last_t.map_or(0.0, |l| t - l);
        for i in 1..n {
            let e = a[i] + f * (b[i] - a[i]) - r[i];
            if !e.is_finite() {
                return Err(format!("{}: value not finite at t = {t}", test.display()));
            }
            // Trapezoid rule of e^2 over the reference times.
            sum[i] += 0.5 * (before[i] * before[i] + e * e) * dt;
            before[i] = e;
            peak[i] = peak[i].max(e.abs());
            low[i] = low[i].min(r[i]);
            high[i] = high[i].max(r[i]);
        }
        span += dt;
        last_t = Some(t);
    }
    if span <= 0.0 {
        return Err(format!(
            "{}: reference has no time span",
            reference.display()
        ));
    }
    Ok((1..n)
        .map(|i| {
            let amplitude = (high[i] - low[i]).max(AMPLITUDE_FLOOR);
            SignalError {
                name: header[i].clone(),
                nrms: (sum[i] / span).sqrt() / amplitude,
                peak: peak[i] / amplitude,
            }
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::compare;

    fn file(name: &str, text: &str) -> std::path::PathBuf {
        let p = std::env::temp_dir().join(format!("suite50-{}-{name}", std::process::id()));
        std::fs::write(&p, text).unwrap();
        p
    }

    #[test]
    fn interpolation_and_known_errors() {
        let r = file("r.csv", "time,v(a),v(b)\n0,0,0\n1,1,1\n2,2,2\n");
        let t = file("t.csv", "time,v(a),v(b)\n0,0,0.2\n2,2,2.2\n");
        let e = compare(&t, &r).unwrap();
        assert!(e[0].nrms < 1e-15 && e[0].peak < 1e-15, "{e:?}");
        assert!((e[1].nrms - 0.1).abs() < 1e-12, "{e:?}");
        assert!((e[1].peak - 0.1).abs() < 1e-12, "{e:?}");
    }

    #[test]
    fn other_signals_are_rejected() {
        let r = file("r2.csv", "time,v(a)\n0,0\n1,1\n");
        let t = file("t2.csv", "time,v(b)\n0,0\n1,1\n");
        assert!(compare(&t, &r).unwrap_err().contains("other signals"));
    }
}

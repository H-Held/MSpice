// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! DC operating point of `lohuwika run` (`.op`, `--op-out`, LoHuWiKa#061). Format:
//! `docs/api/operating-point.md`.

use std::fs::File;
use std::io::{BufWriter, Write};

use lohuwika_core::sim::circuit::{OpOutcome, OperatingPoint};
use lohuwika_spice::import::Simulation;

use crate::csv::push_g10;
use crate::RunOutcome;

/// Code of an operating point that did not converge.
pub(crate) const NOT_CONVERGED: &str = "E1040";

/// CSV `name,value,unit`: `v(<net>)` in V and the voltage source currents in A, sorted
/// by name; numbers as in the transient CSV (10 significant digits).
pub(crate) fn csv(op: &OperatingPoint) -> String {
    let mut rows: Vec<(String, f64, &str)> = op
        .voltages
        .iter()
        .map(|(n, v)| (format!("v({n})"), *v, "V"))
        .chain(op.currents.iter().map(|(n, a)| (n.clone(), *a, "A")))
        .collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    let mut text = String::from("name,value,unit\n");
    for (name, value, unit) in rows {
        text.push_str(&name);
        text.push(',');
        push_g10(&mut text, value);
        text.push(',');
        text.push_str(unit);
        text.push('\n');
    }
    text
}

/// Operating point of `simulation`; messages (notice, errors) to `err`. On failure the
/// [`RunOutcome`] for the caller (exit code 1).
pub(crate) fn compute(
    simulation: &Simulation,
    netlist: &str,
    err: &mut dyn Write,
) -> Result<OperatingPoint, RunOutcome> {
    match simulation.circuit.operating_point(&simulation.settings) {
        Ok(OpOutcome::Converged(op)) => {
            if let Some(aid) = op.aid {
                let _ = writeln!(err, "notice: op converged with {aid}");
            }
            Ok(op)
        }
        Ok(OpOutcome::NotConverged { residual, at }) => {
            let mut r = String::new();
            push_g10(&mut r, residual);
            let text =
                format!("operating point did not converge (largest update {r} at node {at})");
            let _ = writeln!(err, "{netlist}: error {NOT_CONVERGED}: {text}");
            Err(RunOutcome::error(NOT_CONVERGED, text))
        }
        Err(e) => {
            // Same text as a failing transient (e.g. a singular matrix).
            let _ = writeln!(err, "{netlist}: error: simulation failed: {}", e.message());
            Err(RunOutcome::error(
                crate::report::RUN,
                format!("simulation failed: {}", e.message()),
            ))
        }
    }
}

/// Write `text` to `path`.
pub(crate) fn write_file(path: &str, text: &str) -> std::io::Result<()> {
    let mut w = BufWriter::new(File::create(path)?);
    w.write_all(text.as_bytes())?;
    w.flush()
}

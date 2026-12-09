// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors
//! Table of `.meas` results and `.check` verdicts on standard error (MSpice#054).

use std::io::Write;

use mspice_core::sim::circuit::SimResult;
use mspice_spice::measure::{evaluate, Measure, Outcome, Verdict};

use crate::csv::push_g;
use crate::{EXIT_CHECK, EXIT_OK};

/// Significant digits of the table values.
const DIGITS: i32 = 6;

/// Number in the table: 6 significant digits, `-` when absent.
fn num(v: Option<f64>) -> String {
    let mut s = String::new();
    match v {
        Some(v) => push_g(&mut s, v, DIGITS),
        None => s.push('-'),
    }
    s
}

/// One table row: name, value, unit, min, max, result.
fn row(o: &Outcome) -> [String; 6] {
    [
        o.name.clone(),
        o.value
            .map_or_else(|| "undefined".to_owned(), |v| num(Some(v))),
        o.unit.clone(),
        num(o.check.and_then(|c| c.min)),
        num(o.check.and_then(|c| c.max)),
        o.verdict.as_str().to_owned(),
    ]
}

/// Evaluate the measurements and write warnings and the table to `err` (nothing without
/// `.meas`). Returns [`EXIT_CHECK`] with a last line `error E1001: ...` when a check failed.
pub(crate) fn report(measures: &[Measure], result: &SimResult, err: &mut dyn Write) -> i32 {
    if measures.is_empty() {
        return EXIT_OK;
    }
    let outcomes = evaluate(measures, result);
    for o in &outcomes {
        if let (None, Verdict::Unchecked, Some(reason)) = (o.value, o.verdict, &o.reason) {
            let _ = writeln!(err, "warning: .meas {}: {reason}", o.name);
        }
    }
    let head = ["name", "value", "unit", "min", "max", "result"].map(str::to_owned);
    let rows: Vec<[String; 6]> = std::iter::once(head)
        .chain(outcomes.iter().map(row))
        .collect();
    let mut width = [0usize; 6];
    for r in &rows {
        for (w, cell) in width.iter_mut().zip(r) {
            *w = (*w).max(cell.chars().count());
        }
    }
    for r in &rows {
        let cells: Vec<String> = r
            .iter()
            .zip(width)
            .map(|(c, w)| format!("{c:<w$}"))
            .collect();
        let _ = writeln!(err, "{}", cells.join(" | ").trim_end());
    }
    let checks = outcomes
        .iter()
        .filter(|o| o.verdict != Verdict::Unchecked)
        .count();
    let failed = outcomes
        .iter()
        .filter(|o| o.verdict == Verdict::Fail)
        .count();
    if failed == 0 {
        return EXIT_OK;
    }
    let _ = writeln!(err, "error E1001: {failed} of {checks} checks failed");
    EXIT_CHECK
}

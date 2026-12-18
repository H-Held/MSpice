// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Table of `.meas` results and `.check` verdicts on standard error (LoHuWiKa#054).

use std::io::Write;

use lohuwika_core::sim::circuit::SimResult;
use lohuwika_spice::measure::{evaluate, Measure, Outcome, Verdict};

use crate::csv::push_g;
use crate::{EXIT_CHECK, EXIT_OK};

/// Significant digits of the table values.
const DIGITS: i32 = 6;

/// Number with 6 significant digits, `-` when absent (table, report texts).
pub(crate) fn num(v: Option<f64>) -> String {
    let mut s = String::new();
    match v {
        Some(v) => push_g(&mut s, v, DIGITS),
        None => s.push('-'),
    }
    s
}

/// Measured value as text: the number, or `undefined` (table, report texts).
pub(crate) fn value_text(o: &Outcome) -> String {
    o.value
        .map_or_else(|| "undefined".to_owned(), |v| num(Some(v)))
}

/// One table row: name, value, unit, min, max, result.
fn row(o: &Outcome) -> [String; 6] {
    [
        o.name.clone(),
        value_text(o),
        o.unit.clone(),
        num(o.check.and_then(|c| c.min)),
        num(o.check.and_then(|c| c.max)),
        o.verdict.as_str().to_owned(),
    ]
}

/// Evaluate the measurements and write warnings and the table to `err` (nothing without
/// `.meas`). Returns [`EXIT_CHECK`] with a last line `error E1001: ...` when a check failed,
/// and the outcomes for the report files (LoHuWiKa#055).
pub(crate) fn report(
    measures: &[Measure],
    result: &SimResult,
    err: &mut dyn Write,
) -> (i32, Vec<Outcome>) {
    if measures.is_empty() {
        return (EXIT_OK, Vec::new());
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
    if outcomes.iter().all(|o| o.verdict != Verdict::Fail) {
        return (EXIT_OK, outcomes);
    }
    let _ = writeln!(err, "error E1001: {}", failed_text(&outcomes));
    (EXIT_CHECK, outcomes)
}

/// Table of the measurements of a `.step` (LoHuWiKa#062 R3): a first column `step`, one row per
/// measurement and step, in step order; warnings name their step. Returns [`EXIT_CHECK`] with a
/// last line `error E1001: ...` when a check of any step failed (every step check counts).
pub(crate) fn report_steps(steps: &[(usize, Vec<Outcome>)], err: &mut dyn Write) -> i32 {
    if steps.iter().all(|(_, o)| o.is_empty()) {
        return EXIT_OK;
    }
    for (k, outcomes) in steps {
        for o in outcomes {
            if let (None, Verdict::Unchecked, Some(reason)) = (o.value, o.verdict, &o.reason) {
                let _ = writeln!(err, "warning: step {k}: .meas {}: {reason}", o.name);
            }
        }
    }
    let head = ["step", "name", "value", "unit", "min", "max", "result"].map(str::to_owned);
    let rows: Vec<[String; 7]> = std::iter::once(head)
        .chain(steps.iter().flat_map(|(k, outcomes)| {
            outcomes.iter().map(move |o| {
                let [a, b, c, d, e, f] = row(o);
                [k.to_string(), a, b, c, d, e, f]
            })
        }))
        .collect();
    let mut width = [0usize; 7];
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
    let all: Vec<Outcome> = steps.iter().flat_map(|(_, o)| o.iter().cloned()).collect();
    if all.iter().all(|o| o.verdict != Verdict::Fail) {
        return EXIT_OK;
    }
    let _ = writeln!(err, "error E1001: {}", failed_text(&all));
    EXIT_CHECK
}

/// `<n> of <m> checks failed` (E1001).
pub(crate) fn failed_text(outcomes: &[Outcome]) -> String {
    let checks = outcomes
        .iter()
        .filter(|o| o.verdict != Verdict::Unchecked)
        .count();
    let failed = outcomes
        .iter()
        .filter(|o| o.verdict == Verdict::Fail)
        .count();
    format!("{failed} of {checks} checks failed")
}

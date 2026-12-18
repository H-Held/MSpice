// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! `.step` in `lohuwika run` (LoHuWiKa#062, `docs/api/step.md`): one full run per step, on
//! `--jobs` cores at once, written in step order.
//!
//! CSV: first column `step` (from 1), one column per stepped parameter, then the columns of
//! the run; the rows of all steps follow each other. A step that fails gives the line
//! `step <i>: error <code>` instead of its rows; the other steps go on, exit 1 at the end.

use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use lohuwika_core::sim::circuit::Table;
use lohuwika_spice::import::{build_simulation, ImportOptions};
use lohuwika_spice::measure::{evaluate, Outcome};
use lohuwika_spice::netlist::{
    collect_definitions, flatten_stepped, Deck, FlattenOptions, StepSweep,
};
use lohuwika_spice::parts::PartLibrary;

use crate::csv::push_g10;
use crate::{
    measure_cmd, parts_cmd, print_warnings, report, save_columns, simulation_failed, table_file,
    RunOutcome, EXIT_INPUT,
};

/// What a `.step` run needs besides the steps.
pub(crate) struct Steps<'a> {
    pub netlist: &'a str,
    pub deck: &'a Deck,
    pub sweep: &'a StepSweep,
    pub opt: &'a ImportOptions,
    pub max_steps: Option<u64>,
    pub libraries: &'a [String],
    pub save: &'a [String],
    /// `-o`; empty: standard output.
    pub output: &'a str,
    /// `--jobs`; `None`: the allowed cores.
    pub jobs: Option<usize>,
    /// `--threads` (one run): used only with one job.
    pub threads: Option<usize>,
}

/// Result of one step.
#[derive(Default)]
struct Done {
    /// Header line and rows of its CSV (without the step columns).
    csv: Vec<u8>,
    /// Its warnings and errors, in the order of a single run.
    text: Vec<u8>,
    outcomes: Vec<Outcome>,
    /// Code of the error that stopped it.
    failed: Option<String>,
}

/// Check the stepped parameters against the global `.param` lines (E1051).
pub(crate) fn unknown_parameter(deck: &Deck, sweep: &StepSweep) -> Option<String> {
    let defs = collect_definitions(deck, &mut Vec::new());
    let known = &defs.scopes[0].params;
    sweep
        .params
        .iter()
        .find(|p| !known.iter().any(|(n, _)| n == *p))
        .cloned()
}

/// Run every step and write CSV, progress, warnings and the measurement table.
pub(crate) fn run(s: &Steps<'_>, out: &mut dyn Write, err: &mut dyn Write) -> RunOutcome {
    let library = if s.libraries.is_empty() {
        None
    } else {
        match parts_cmd::load(s.libraries, err) {
            Ok(l) => Some(l),
            Err(failed) => return failed,
        }
    };
    let n = s.sweep.runs.len();
    let jobs = s
        .jobs
        .unwrap_or_else(crate::cores::allowed_cores)
        .clamp(1, n);
    // With several jobs each run takes one core, output included (062 Findings).
    let threads = if jobs > 1 { Some(1) } else { s.threads };
    let done: Vec<Mutex<Option<Done>>> = (0..n).map(|_| Mutex::new(None)).collect();
    let next = AtomicUsize::new(0);
    let work = || loop {
        let k = next.fetch_add(1, Ordering::Relaxed);
        if k >= n {
            break;
        }
        let d = one(s, library.as_ref(), k, threads);
        *done[k]
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(d);
    };
    if jobs == 1 {
        work();
    } else {
        std::thread::scope(|scope| {
            for _ in 0..jobs {
                scope.spawn(work);
            }
        });
    }
    let mut csv = Vec::new();
    let mut header = false;
    let mut failed = false;
    let mut measured = Vec::new();
    for (k, slot) in done.into_iter().enumerate() {
        let d = slot
            .into_inner()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .unwrap_or_default();
        let values = &s.sweep.runs[k];
        let named: Vec<String> = s
            .sweep
            .params
            .iter()
            .zip(values)
            .map(|(p, v)| {
                let mut t = format!("{p}=");
                push_g10(&mut t, *v);
                t
            })
            .collect();
        let _ = writeln!(err, "step {}/{n}: {}", k + 1, named.join(" "));
        let _ = err.write_all(&d.text);
        if let Some(code) = &d.failed {
            failed = true;
            csv.extend_from_slice(format!("step {}: error {code}\n", k + 1).as_bytes());
            continue;
        }
        let mut lines = d.csv.split_inclusive(|&b| b == b'\n');
        let head = lines.next().unwrap_or_default();
        if !header {
            header = true;
            let mut h = String::from("step");
            for p in &s.sweep.params {
                h.push(',');
                h.push_str(p);
            }
            h.push(',');
            csv.extend_from_slice(h.as_bytes());
            csv.extend_from_slice(head);
        }
        let mut prefix = (k + 1).to_string();
        for v in values {
            prefix.push(',');
            push_g10(&mut prefix, *v);
        }
        prefix.push(',');
        for line in lines {
            csv.extend_from_slice(prefix.as_bytes());
            csv.extend_from_slice(line);
        }
        measured.push((k + 1, d.outcomes));
    }
    if s.output.is_empty() {
        let _ = out.write_all(&csv);
    } else if std::fs::write(s.output, &csv).is_err() {
        let _ = writeln!(err, "lohuwika: error: cannot write '{}'", s.output);
        return RunOutcome::error(report::RUN, format!("cannot write '{}'", s.output));
    }
    let code = measure_cmd::report_steps(&measured, err);
    if failed {
        let failed: Vec<String> = (1..=n)
            .filter(|k| !measured.iter().any(|(m, _)| m == k))
            .map(|k| k.to_string())
            .collect();
        let text = format!(".step: step {} failed", failed.join(", "));
        let _ = writeln!(err, "lohuwika: error: {text}");
        return RunOutcome::error(report::RUN, text);
    }
    let outcomes: Vec<Outcome> = measured.into_iter().flat_map(|(_, o)| o).collect();
    let errors = if code == crate::EXIT_CHECK {
        vec![("E1001".to_owned(), measure_cmd::failed_text(&outcomes))]
    } else {
        Vec::new()
    };
    RunOutcome {
        code,
        outcomes,
        errors,
        power: Vec::new(),
    }
}

/// Step `k`: build, run, CSV and measurements.
fn one(s: &Steps<'_>, library: Option<&PartLibrary>, k: usize, threads: Option<usize>) -> Done {
    let mut d = Done::default();
    let values: Vec<(String, f64)> = s
        .sweep
        .params
        .iter()
        .cloned()
        .zip(s.sweep.runs[k].iter().copied())
        .collect();
    let flat = flatten_stepped(
        s.deck,
        &FlattenOptions::default(),
        library.is_some(),
        &values,
    );
    let built = match library {
        None => build_simulation(&flat, s.opt).map_err(|e| {
            let mut errors = Vec::new();
            for diag in e.diagnostics() {
                let _ = writeln!(d.text, "{}", diag.format());
                errors.push(report::diagnostic(diag));
            }
            RunOutcome::failed(errors)
        }),
        Some(lib) => parts_cmd::from_flat(&flat, lib, s.opt, &mut d.text),
    };
    let mut simulation = match built {
        Ok(sim) => sim,
        Err(failed) => return stopped(d, &failed),
    };
    for w in &simulation.warnings {
        let _ = writeln!(d.text, "{}", w.format_with("warning"));
    }
    if !simulation.transient {
        let text = ".step needs a .tran analysis";
        let _ = writeln!(d.text, "{}: error E1053: {text}", s.netlist);
        d.failed = Some("E1053".to_owned());
        return d;
    }
    simulation.settings.max_steps = s.max_steps;
    simulation.settings.threads = threads.unwrap_or(0);
    let mut warning = String::new();
    let ran = simulation
        .circuit
        .run_table_with_warning(&simulation.settings, &mut warning);
    print_warnings(&mut d.text, "", &warning);
    let result = match ran {
        Ok(t) => t.into_samples(),
        Err(e) => {
            let failed = simulation_failed(&mut d.text, s.netlist, &e);
            return stopped(d, &failed);
        }
    };
    let table = Table::from_samples(&simulation.shown(&result));
    let mut options = table_file::Output::default();
    match save_columns(
        &table.result.nodes,
        &table.result.currents,
        &simulation,
        s.save,
    ) {
        Ok(columns) => options.save = columns,
        Err((code, text)) => {
            let _ = writeln!(d.text, "{text}");
            d.failed = Some(code);
            return d;
        }
    }
    if table_file::write(&table, simulation.start, &options, threads, &mut d.csv).is_err() {
        d.failed = Some(report::RUN.to_owned());
        return d;
    }
    d.outcomes = evaluate(&simulation.measures, &result);
    d
}

/// A step stopped by `failed`: its first error code.
fn stopped(mut d: Done, failed: &RunOutcome) -> Done {
    d.failed = Some(
        failed
            .errors
            .first()
            .map_or_else(|| report::RUN.to_owned(), |e| e.0.clone()),
    );
    d
}

/// Exit code of a run whose `.step` lines cannot run: E1050 to E1053 with the netlist line.
pub(crate) fn refused(
    err: &mut dyn Write,
    code: &str,
    file: &str,
    line: usize,
    text: &str,
) -> RunOutcome {
    let _ = writeln!(err, "{file}:{line}: error {code}: {text}");
    RunOutcome {
        code: EXIT_INPUT,
        ..RunOutcome::error(code, text.to_owned())
    }
}

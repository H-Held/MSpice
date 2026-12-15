// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! `lohuwika run --cosim <file.toml> [--events <file>]` (LoHuWiKa#057): co-simulation with
//! firmware endpoints, `docs/api/cosim.md`.

use std::fs::File;
use std::io::{BufWriter, Write};

use lohuwika_core::sim::circuit::SimResult;
use lohuwika_spice::import::Simulation;

use crate::report;
use crate::RunOutcome;

/// Outcome of a co-simulation run for `simulate`.
pub(crate) enum Ran {
    /// Run to the end.
    Done(SimResult),
    /// Stopped before it started (no CSV).
    Failed(RunOutcome),
    /// Stopped during the run: CSV up to `at`, then `# stopped at <at> s`.
    Stopped {
        result: SimResult,
        at: f64,
        failed: RunOutcome,
    },
}

/// Print `error <code>: <text>` (E1013 as the normal simulation failure).
fn print_error(err: &mut dyn Write, netlist: &str, code: &str, text: &str) {
    if code == "E1013" {
        let _ = writeln!(err, "{netlist}: error: {text}");
    } else {
        let _ = writeln!(err, "lohuwika: error {code}: {text}");
    }
}

/// Outcome for the run report (E1013 as the normal simulation failure).
fn outcome_of(code: &'static str, text: String) -> RunOutcome {
    let code = if code == "E1013" { report::RUN } else { code };
    RunOutcome::error(code, text)
}

fn failed(err: &mut dyn Write, netlist: &str, code: &'static str, text: String) -> Ran {
    print_error(err, netlist, code, &text);
    Ran::Failed(outcome_of(code, text))
}

/// Read `config`, run the co-simulation of `sim`, write `events` if given.
pub(crate) fn run(
    netlist: &str,
    sim: &mut Simulation,
    config: &str,
    events: &str,
    err: &mut dyn Write,
) -> Ran {
    let text = match std::fs::read_to_string(config) {
        Ok(t) => t,
        Err(e) => return failed(err, netlist, "E1027", format!("{config}: cannot read: {e}")),
    };
    let cfg = match lohuwika_cosim::config::parse(&text) {
        Ok(c) => c,
        Err(e) => {
            return failed(
                err,
                netlist,
                "E1027",
                format!("{config}:{}:{}: {}", e.line, e.col, e.message),
            )
        }
    };
    let mut sink = None;
    if !events.is_empty() {
        match File::create(events) {
            Ok(f) => sink = Some(BufWriter::new(f)),
            Err(e) => {
                return failed(
                    err,
                    netlist,
                    "E1027",
                    format!("cannot write events file {events}: {e}"),
                )
            }
        }
    }
    let version = lohuwika_core::version::version();
    let outcome = lohuwika_cosim::run::run(
        &mut sim.circuit,
        &sim.settings,
        &cfg,
        version,
        sink.as_mut().map(|w| w as &mut dyn Write),
    );
    if let Some(mut w) = sink {
        let _ = w.flush();
    }
    for n in &outcome.notices {
        let _ = writeln!(err, "lohuwika: notice: {n}");
    }
    let Some(e) = outcome.error else {
        return Ran::Done(outcome.result);
    };
    print_error(err, netlist, e.code, &e.text);
    let fail = outcome_of(e.code, e.text.clone());
    match outcome.stopped_at {
        Some(at) if e.keeps_samples() => Ran::Stopped {
            result: outcome.result,
            at,
            failed: fail,
        },
        _ => Ran::Failed(fail),
    }
}

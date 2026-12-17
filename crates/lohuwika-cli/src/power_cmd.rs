// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Supply current per power state (LoHuWiKa#106): `lohuwika run --power <file.csv>` and the
//! `power` messages of co-simulation endpoints, `docs/api/power.md`.

use std::io::Write;

use lohuwika_core::sim::circuit::{SimResult, Transient};
use lohuwika_cosim::error::CosimError;
use lohuwika_cosim::run::Power;
use lohuwika_spice::import::Simulation;
use lohuwika_spice::parts::power::{
    parse_stimulus, PowerEvent, PowerPart, PowerRun, StateUse, StimulusError,
};

use crate::{report, RunOutcome};

/// Events of the stimulus file `path`; none without a path.
pub(crate) fn read(path: &str) -> Result<Vec<PowerEvent>, StimulusError> {
    if path.is_empty() {
        return Ok(Vec::new());
    }
    let text = std::fs::read_to_string(path).map_err(|e| StimulusError {
        code: "E1401",
        message: format!("power stimulus: cannot read {path}: {e}"),
    })?;
    parse_stimulus(&text)
}

/// Print `error <code>: <text>`; nothing runs.
pub(crate) fn stop(e: &StimulusError, err: &mut dyn Write) -> RunOutcome {
    let _ = writeln!(err, "lohuwika: error {e}");
    RunOutcome::error(e.code, e.message.clone())
}

/// Run without co-simulation, power states from `events`.
pub(crate) fn run(
    netlist: &str,
    sim: &mut Simulation,
    events: &[PowerEvent],
    err: &mut dyn Write,
) -> Result<SimResult, RunOutcome> {
    let mut power = PowerRun {
        parts: &mut sim.power,
        events,
        notices: Vec::new(),
    };
    let mut tr = Transient::new();
    let mut outcome = tr.start(&sim.circuit, &sim.settings);
    if outcome.is_ok() {
        if let Err(e) = power.start(&mut tr, sim.settings.stop) {
            return Err(stop(&e, err));
        }
        for n in &power.notices {
            let _ = writeln!(err, "lohuwika: notice: {n}");
        }
        outcome = tr.advance_to(sim.settings.stop);
    }
    let result = tr.into_result().unwrap_or_default();
    crate::print_warnings(err, "", &result.warning);
    match outcome {
        Ok(()) => Ok(result),
        Err(e) => {
            let text = format!("simulation failed: {}", e.message());
            let _ = writeln!(err, "{netlist}: error: {text}");
            Err(RunOutcome::error(report::RUN, text))
        }
    }
}

/// Time and energy per state of every part that has states.
pub(crate) fn usage(parts: &[PowerPart], r: &SimResult) -> Vec<StateUse> {
    parts.iter().flat_map(|p| p.usage(r)).collect()
}

/// Power states in a co-simulation.
pub(crate) struct Follow<'a> {
    pub run: PowerRun<'a>,
    /// End of the run in s.
    pub stop: f64,
}

impl Power for Follow<'_> {
    fn start(&mut self, tr: &mut Transient<'_>, parts: &[(&str, &str)]) -> Result<(), CosimError> {
        for (endpoint, part) in parts {
            if !self.run.parts.iter().any(|p| p.name() == *part) {
                return Err(CosimError::new(
                    "E1402",
                    format!("endpoint {endpoint}: no library part '{part}' in the netlist"),
                ));
            }
        }
        self.run
            .start(tr, self.stop)
            .map_err(|e| CosimError::new(e.code, e.message))
    }

    fn change(
        &mut self,
        tr: &mut Transient<'_>,
        part: &str,
        t: u64,
        state: (&str, &str),
        clock_hz: Option<u64>,
    ) -> Result<Option<String>, CosimError> {
        self.run
            .change(tr, part, t, state, clock_hz.map(|hz| hz as f64))
            .map_err(|e| CosimError::new("E1013", format!("simulation failed: {}", e.message())))
    }
}

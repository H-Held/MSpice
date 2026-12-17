// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! CSV of `lohuwika run -o <file>` written while the simulation runs: the memory does not
//! grow with the simulated time.
//!
//! The text goes to a part file next to the output, renamed at the end. A failed run leaves
//! the output file as it was, as if the CSV were written after the run.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

use lohuwika_core::sim::circuit::SimResult;
use lohuwika_spice::import::Simulation;

use crate::csv::{header, stream_rows};
use crate::timing::Timing;

/// Part file of a streamed run; removed unless the run succeeds.
pub(crate) struct StreamFile {
    file: File,
    part: PathBuf,
    output: PathBuf,
}

impl Drop for StreamFile {
    fn drop(&mut self) {
        // Already renamed after a successful run: nothing to remove then.
        let _ = fs::remove_file(&self.part);
    }
}

impl StreamFile {
    /// `None` when the run needs all samples at the end (measurements, library parts,
    /// co-simulation), writes to standard output, or `output` is no plain file that can be
    /// replaced. The CSV is then written after the run.
    pub(crate) fn open(output: &str, simulation: &Simulation, cosim: bool) -> Option<Self> {
        if output.is_empty()
            || cosim
            || simulation.parts.is_some()
            || !simulation.measures.is_empty()
        {
            return None;
        }
        let path = Path::new(output);
        match fs::symlink_metadata(path) {
            Ok(m) if !m.is_file() => return None,
            Ok(_) => drop(OpenOptions::new().write(true).open(path).ok()?),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(_) => return None,
        }
        let mut name = path.file_name()?.to_os_string();
        name.push(format!(".part-{}", std::process::id()));
        let part = path.with_file_name(name);
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&part)
            .ok()?;
        Some(Self {
            file,
            part,
            output: path.to_owned(),
        })
    }

    /// Simulate and write. The outer error is one of the file, the inner one of the
    /// simulation. `begin`: start of the solve phase. `warning`: the engine warnings, also
    /// of a failed run.
    pub(crate) fn run(
        mut self,
        simulation: &Simulation,
        threads: Option<usize>,
        begin: Instant,
        timing: &mut Timing,
        warning: &mut String,
    ) -> io::Result<lohuwika_core::Result<SimResult>> {
        let allowed = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
        let threads = threads.map_or(allowed, |n| n.min(allowed));
        let circuit = &simulation.circuit;
        let (nodes, currents) = circuit.columns();
        self.file.write_all(header(&nodes, &currents).as_bytes())?;
        let mut samples = 0;
        let (result, written) = stream_rows(&mut self.file, simulation.start, threads, |rows| {
            let result = circuit.run_rows_with_warning(&simulation.settings, warning, &mut |row| {
                samples += 1;
                rows.push(row);
            });
            timing.solve = begin.elapsed();
            result
        });
        timing.samples = samples;
        let result = match result {
            Ok(result) => result,
            Err(e) => return Ok(Err(e)),
        };
        written?;
        fs::rename(&self.part, &self.output)?;
        timing.output = begin.elapsed().saturating_sub(timing.solve);
        Ok(Ok(result))
    }
}

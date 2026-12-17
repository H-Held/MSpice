// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Samples of a transient as one flat table in memory.

use super::compiled::{self, Stop};
use super::spill::{free_ram, Buffer, FilePages};
use super::transient::{self, Rows};
use super::{Circuit, Sample, Settings, SimResult};
use crate::error::Result;
use std::time::Duration;

/// Values per block, about 1 MiB: the table grows without copying.
const BLOCK_VALUES: usize = 1 << 17;
/// Values per block in a temporary file, about 256 MiB.
const FILE_VALUES: usize = 1 << 25;
/// The free RAM is asked for after this many blocks.
const ASK_EVERY: usize = 64;

/// Result of [`Circuit::run_table`]: rows `time, node voltages without ground, probed
/// currents`.
#[derive(Debug, Clone, Default)]
pub struct Table {
    /// Names and counters of the run; `samples` is empty.
    pub result: SimResult,
    /// Time to turn the netlist into machine code (zero without [`Settings::compiled`]).
    pub plan: Duration,
    /// Why the general solver did the run although [`Settings::compiled`] was set.
    pub fallback: Option<&'static str>,
    columns: usize,
    blocks: Vec<Buffer>,
    /// The RAM is used up: new blocks go to temporary files.
    to_file: bool,
}

impl Table {
    fn push(&mut self, row: &[f64]) {
        self.columns = row.len();
        if !self.blocks.last_mut().is_some_and(|b| b.push(row)) {
            let mut b = self.new_block(row.len().max(1));
            b.push(row);
            self.blocks.push(b);
        }
    }

    /// RAM as long as enough is free, then pages of a temporary file. Without space on the
    /// disk it stays RAM.
    fn new_block(&mut self, columns: usize) -> Buffer {
        if !self.to_file && self.blocks.len() % ASK_EVERY == ASK_EVERY - 1 {
            let need = (ASK_EVERY * BLOCK_VALUES * 8) as u64;
            self.to_file = free_ram().is_some_and(|free| free < need);
        }
        let values = |most: usize| (most / columns).max(1) * columns;
        if self.to_file {
            if let Some(pages) = FilePages::new(values(FILE_VALUES)) {
                return Buffer::File(pages);
            }
        }
        Buffer::Ram(Vec::with_capacity(values(BLOCK_VALUES)))
    }

    /// Values per row.
    #[must_use]
    pub fn columns(&self) -> usize {
        self.columns
    }

    /// Number of rows.
    #[must_use]
    pub fn len(&self) -> usize {
        self.blocks.iter().map(|b| b.len()).sum::<usize>() / self.columns.max(1)
    }

    /// No rows.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.blocks.is_empty()
    }

    /// Rows in time order.
    pub fn rows(&self) -> impl Iterator<Item = &[f64]> {
        let n = self.columns.max(1);
        self.blocks.iter().flat_map(move |b| b.chunks_exact(n))
    }

    /// Consecutive whole rows in pieces, in time order.
    pub fn blocks(&self) -> impl Iterator<Item = &[f64]> {
        self.blocks.iter().map(|b| &**b)
    }

    /// The table of a finished run.
    #[must_use]
    pub fn from_samples(r: &SimResult) -> Self {
        let mut table = Self::default();
        table.result.nodes.clone_from(&r.nodes);
        table.result.currents.clone_from(&r.currents);
        let mut row = Vec::new();
        for s in &r.samples {
            row.clear();
            row.push(s.time);
            row.extend(s.volts.iter().skip(1).chain(&s.amps));
            table.push(&row);
        }
        table
    }

    /// The run as [`Circuit::run`] returns it.
    #[must_use]
    pub fn into_samples(self) -> SimResult {
        let nodes = self.result.nodes.len();
        let mut samples = Vec::with_capacity(self.len());
        for row in self.rows() {
            let mut volts = Vec::with_capacity(nodes);
            volts.push(0.0);
            volts.extend_from_slice(&row[1..nodes]);
            samples.push(Sample {
                time: row[0],
                volts,
                amps: row[nodes..].to_vec(),
            });
        }
        SimResult {
            samples,
            ..self.result
        }
    }
}

pub(super) fn run(c: &Circuit, cfg: &Settings, warning: &mut String) -> Result<Table> {
    let mut table = Table::default();
    let mut fallback = None;
    if cfg.compiled {
        let mut sink = |row: &[f64]| table.push(row);
        let mut rows = Rows {
            sink: &mut sink,
            row: Vec::new(),
        };
        match compiled::run(c, cfg, warning, &mut rows) {
            Ok((result, plan)) => {
                table.result = result;
                table.plan = plan;
                return Ok(table);
            }
            Err(Stop::Failed(e)) => return Err(e),
            Err(Stop::Unsupported(why)) => fallback = Some(why),
        }
        table = Table::default();
    }
    table.result = transient::run_rows(c, cfg, warning, &mut |row| table.push(row))?;
    table.fallback = fallback;
    Ok(table)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same rows from RAM and from temporary files, also across their border.
    #[test]
    fn rows_do_not_depend_on_where_they_are_kept() {
        let row = |k: usize| [k as f64, k as f64 * 0.5, -1.0 / (k as f64 + 1.0)];
        let mut table = Table::default();
        for k in 0..100_000 {
            table.to_file = k >= 50_000;
            table.push(&row(k));
        }
        let files = table.blocks.iter().filter(|b| matches!(b, Buffer::File(_)));
        let possible = cfg!(any(
            windows,
            all(target_os = "linux", target_pointer_width = "64")
        ));
        assert_eq!(files.count(), usize::from(possible));
        assert_eq!(table.len(), 100_000);
        assert!(table.rows().enumerate().all(|(k, r)| r == row(k)));
    }
}

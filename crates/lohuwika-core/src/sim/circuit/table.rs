// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Samples of a transient as one flat table in memory.

use super::compiled::{self, Stop};
use super::transient::{self, Rows};
use super::{Circuit, Sample, Settings, SimResult};
use crate::error::Result;
use std::time::Duration;

/// Values per block, about 1 MiB: the table grows without copying.
const BLOCK_VALUES: usize = 1 << 17;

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
    blocks: Vec<Vec<f64>>,
}

impl Table {
    fn push(&mut self, row: &[f64]) {
        self.columns = row.len();
        match self.blocks.last_mut() {
            Some(b) if b.len() + row.len() <= b.capacity() => b.extend_from_slice(row),
            _ => {
                let whole = (BLOCK_VALUES / row.len().max(1)).max(1) * row.len();
                let mut b = Vec::with_capacity(whole);
                b.extend_from_slice(row);
                self.blocks.push(b);
            }
        }
    }

    /// Values per row.
    #[must_use]
    pub fn columns(&self) -> usize {
        self.columns
    }

    /// Number of rows.
    #[must_use]
    pub fn len(&self) -> usize {
        self.blocks.iter().map(Vec::len).sum::<usize>() / self.columns.max(1)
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
        self.blocks.iter().map(Vec::as_slice)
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

pub(super) fn run(c: &Circuit, cfg: &Settings) -> Result<Table> {
    let mut table = Table::default();
    let mut fallback = None;
    if cfg.compiled {
        let mut sink = |row: &[f64]| table.push(row);
        let mut rows = Rows {
            sink: &mut sink,
            row: Vec::new(),
        };
        match compiled::run(c, cfg, &mut rows) {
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
    table.result = transient::run_rows(c, cfg, &mut |row| table.push(row))?;
    table.fallback = fallback;
    Ok(table)
}

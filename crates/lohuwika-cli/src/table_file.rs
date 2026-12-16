// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Output of `lohuwika run` from the finished table in memory, as CSV or as a binary file, and
//! `lohuwika convert`, which turns the binary file into the same CSV.
//!
//! Binary file (docs/api/table-file.md), little endian: magic `LHWKTAB1`, rows `u64`, columns
//! `u32`, header bytes `u32`, header (UTF-8, the CSV header line without line end, padded with
//! spaces to a multiple of 8), then the rows as `f64`.

#![allow(unsafe_code)] // affinity of the process, see `allowed_cores`

use std::io::{self, Read, Write};
use std::sync::mpsc::{sync_channel, Receiver};

use lohuwika_core::sim::circuit::Table;

use crate::csv::{header, write_g10};

const MAGIC: &[u8; 8] = b"LHWKTAB1";
/// Fixed part before the header text.
const FIXED: usize = 24;
/// Values formatted as one piece, about 200 KiB of text.
const PIECE_VALUES: usize = 1 << 14;

/// Values that `convert` holds at once, 64 MiB.
const PART_VALUES: usize = 1 << 23;

/// File format of `run -o`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Format {
    #[default]
    Csv,
    Binary,
}

impl Format {
    pub(crate) fn parse(s: &str) -> Option<Self> {
        match s {
            "csv" => Some(Self::Csv),
            "bin" => Some(Self::Binary),
            _ => None,
        }
    }
}

/// Write the rows of `table` from time `start` on.
pub(crate) fn write(
    table: &Table,
    start: f64,
    format: Format,
    threads: Option<usize>,
    out: &mut dyn Write,
) -> io::Result<()> {
    let columns = table.columns().max(1);
    let head = header(&table.result.nodes, &table.result.currents);
    // The times ascend: whole blocks and the beginning of one block are left out.
    let blocks: Vec<&[f64]> = table
        .blocks()
        .map(|b| {
            let early = b.chunks_exact(columns).take_while(|r| r[0] < start).count();
            &b[early * columns..]
        })
        .collect();
    match format {
        Format::Csv => {
            out.write_all(head.as_bytes())?;
            write_csv_rows(&blocks, columns, threads, out)
        }
        Format::Binary => {
            let mut head = head.trim_end().to_owned();
            while head.len() % 8 != 0 {
                head.push(' ');
            }
            let rows = blocks.iter().map(|b| b.len()).sum::<usize>() / columns;
            out.write_all(MAGIC)?;
            out.write_all(&(rows as u64).to_le_bytes())?;
            out.write_all(&(columns as u32).to_le_bytes())?;
            out.write_all(&(head.len() as u32).to_le_bytes())?;
            out.write_all(head.as_bytes())?;
            let mut bytes = Vec::with_capacity(PIECE_VALUES * 8);
            for piece in blocks.iter().flat_map(|b| b.chunks(PIECE_VALUES)) {
                bytes.clear();
                bytes.extend(piece.iter().flat_map(|v| v.to_le_bytes()));
                out.write_all(&bytes)?;
            }
            out.flush()
        }
    }
}

/// Rows as CSV text. Thread `k` of `n` formats the pieces `k, k + n, ...`; the caller writes
/// them in order. The text does not depend on the number of threads.
fn write_csv_rows(
    blocks: &[&[f64]],
    columns: usize,
    threads: Option<usize>,
    out: &mut dyn Write,
) -> io::Result<()> {
    let size = (PIECE_VALUES / columns).max(1) * columns;
    let pieces: Vec<&[f64]> = blocks.iter().flat_map(|b| b.chunks(size)).collect();
    let allowed = allowed_cores();
    let threads = threads
        .map_or(allowed, |n| n.min(allowed))
        .min(pieces.len());
    if threads <= 1 {
        let mut text = Vec::new();
        for p in &pieces {
            format_rows(p, columns, &mut text);
            out.write_all(&text)?;
        }
        return out.flush();
    }
    std::thread::scope(|scope| {
        let texts: Vec<Receiver<Vec<u8>>> = (0..threads)
            .map(|k| {
                // Two finished pieces may wait per thread: bounds the memory.
                let (tx, rx) = sync_channel(2);
                let own = pieces.iter().skip(k).step_by(threads);
                scope.spawn(move || {
                    for p in own {
                        let mut text = Vec::new();
                        format_rows(p, columns, &mut text);
                        // The receiver is gone after a write error.
                        if tx.send(text).is_err() {
                            return;
                        }
                    }
                });
                rx
            })
            .collect();
        for k in 0..pieces.len() {
            let text = texts[k % threads]
                .recv()
                .map_err(|_| io::Error::other("CSV formatting thread failed"))?;
            out.write_all(&text)?;
        }
        out.flush()
    })
}

fn format_rows(rows: &[f64], columns: usize, text: &mut Vec<u8>) {
    text.clear();
    text.reserve(rows.len() * 14);
    for row in rows.chunks_exact(columns) {
        for (i, v) in row.iter().enumerate() {
            if i > 0 {
                text.push(b',');
            }
            write_g10(text, *v);
        }
        text.push(b'\n');
    }
}

/// An opened binary table: the head is read and the length of the file fits it.
pub(crate) struct Stored<R> {
    input: R,
    header: String,
    columns: usize,
    values: usize,
}

impl<R: Read> Stored<R> {
    /// Check the head of a table file of `length` bytes.
    ///
    /// # Errors
    /// `InvalidData` with a message for a file that is no complete table, else the error of the
    /// reader.
    pub(crate) fn open(mut input: R, length: u64) -> io::Result<Self> {
        let bad = |text: &str| io::Error::new(io::ErrorKind::InvalidData, text);
        let damaged = || bad("table file is damaged or incomplete");
        let mut fixed = [0; FIXED];
        if length < FIXED as u64 {
            return Err(bad("not a LoHuWiKa table file"));
        }
        input.read_exact(&mut fixed)?;
        if &fixed[..8] != MAGIC {
            return Err(bad("not a LoHuWiKa table file"));
        }
        let word = |at: usize, n: usize| {
            let mut w = [0; 8];
            w[..n].copy_from_slice(&fixed[at..at + n]);
            u64::from_le_bytes(w)
        };
        let (rows, columns, head) = (word(8, 8), word(16, 4), word(20, 4));
        let values = rows.checked_mul(columns);
        let size = values
            .and_then(|n| n.checked_mul(8))
            .and_then(|n| n.checked_add(FIXED as u64 + head));
        if columns == 0 || size != Some(length) {
            return Err(damaged());
        }
        let mut header = vec![0; head as usize];
        input.read_exact(&mut header)?;
        let header = String::from_utf8(header).map_err(|_| damaged())?;
        Ok(Self {
            input,
            header,
            columns: columns as usize,
            values: values.and_then(|n| n.try_into().ok()).ok_or_else(damaged)?,
        })
    }

    /// Write the CSV `run` would have written. Holds one part of the table at a time.
    pub(crate) fn write_csv(
        mut self,
        threads: Option<usize>,
        out: &mut dyn Write,
    ) -> io::Result<()> {
        writeln!(out, "{}", self.header.trim_end())?;
        let part = (PART_VALUES / self.columns).max(1) * self.columns;
        let mut bytes = Vec::new();
        let mut rows: Vec<f64> = Vec::new();
        while self.values > 0 {
            let n = part.min(self.values);
            self.values -= n;
            bytes.resize(8 * n, 0);
            self.input.read_exact(&mut bytes)?;
            let value =
                |b: &[u8]| f64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]);
            rows.clear();
            rows.extend(bytes.chunks_exact(8).map(value));
            write_csv_rows(&[&rows], self.columns, threads, out)?;
        }
        out.flush()
    }
}

/// Cores this process may use. `available_parallelism` knows CPU sets and quotas on Linux, but
/// ignores the affinity of the process and the CPU limit of its job object on Windows.
pub(crate) fn allowed_cores() -> usize {
    let all = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
    let own = affinity().map_or(all, |n| n.min(all));
    cpu_rate().map_or(own, |r| own.min(share(all, r))).max(1)
}

/// Whole cores that `rate` (hundredths of a percent of all cores) pays for, rounded up.
fn share(cores: usize, rate: u32) -> usize {
    (cores * rate as usize).div_ceil(10_000)
}

/// Hard CPU limit of the job object, in hundredths of a percent of all cores.
#[cfg(windows)]
fn cpu_rate() -> Option<u32> {
    const CPU_RATE_CONTROL: i32 = 15;
    const ENABLED_HARD_CAP: u32 = 0x1 | 0x4;
    #[link(name = "kernel32")]
    extern "system" {
        fn QueryInformationJobObject(
            job: *mut core::ffi::c_void,
            class: i32,
            info: *mut [u32; 2],
            bytes: u32,
            written: *mut u32,
        ) -> i32;
    }
    let mut info = [0_u32; 2]; // flags, rate
                               // SAFETY: `info` has the 8 bytes of JOBOBJECT_CPU_RATE_CONTROL_INFORMATION; a null job is
                               // the one of this process, a null `written` is allowed.
    let ok = unsafe {
        QueryInformationJobObject(
            std::ptr::null_mut(),
            CPU_RATE_CONTROL,
            &mut info,
            8,
            std::ptr::null_mut(),
        )
    };
    (ok != 0 && info[0] & ENABLED_HARD_CAP == ENABLED_HARD_CAP && info[1] > 0).then_some(info[1])
}

#[cfg(not(windows))]
fn cpu_rate() -> Option<u32> {
    None
}

#[cfg(windows)]
fn affinity() -> Option<usize> {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> *mut core::ffi::c_void;
        fn GetProcessAffinityMask(
            process: *mut core::ffi::c_void,
            own: *mut usize,
            system: *mut usize,
        ) -> i32;
    }
    let (mut own, mut system) = (0, 0);
    // SAFETY: both pointers are valid for writes; the pseudo handle needs no closing.
    let ok = unsafe { GetProcessAffinityMask(GetCurrentProcess(), &mut own, &mut system) };
    // 0: the process runs in several processor groups.
    (ok != 0 && own != 0).then_some(own.count_ones() as usize)
}

#[cfg(not(windows))]
fn affinity() -> Option<usize> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::csv::format_g10;

    #[test]
    fn a_cpu_limit_counts_as_whole_cores() {
        assert_eq!(share(12, 10_000), 12);
        assert_eq!(share(12, 5_000), 6);
        // 1 % of 12 cores still needs one.
        assert_eq!(share(12, 100), 1);
    }

    fn values(rows: usize) -> Vec<f64> {
        (0..rows)
            .flat_map(|i| [i as f64 * 1e-6, (i as f64 * 0.1).sin(), -(i as f64) * 1e-9])
            .collect()
    }

    #[test]
    fn text_does_not_depend_on_threads_or_blocks() {
        let v = values(50_000);
        let mut want = String::new();
        for r in v.chunks(3) {
            let cells: Vec<String> = r.iter().map(|&v| format_g10(v)).collect();
            want.push_str(&cells.join(","));
            want.push('\n');
        }
        for threads in [Some(1), Some(2), Some(3), Some(12), None] {
            for cut in [0, 3, 60_000] {
                let mut out = Vec::new();
                write_csv_rows(&[&v[..cut], &v[cut..]], 3, threads, &mut out).expect("memory");
                assert!(out == want.as_bytes(), "{threads:?} {cut}");
            }
        }
    }

    #[test]
    fn write_error_is_returned_without_hanging() {
        struct Full(usize);
        impl Write for Full {
            fn write(&mut self, b: &[u8]) -> io::Result<usize> {
                self.0 += 1;
                if self.0 > 2 {
                    return Err(io::Error::other("disk full"));
                }
                Ok(b.len())
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let v = values(200_000);
        for threads in [Some(1), Some(2)] {
            let e = write_csv_rows(&[&v], 3, threads, &mut Full(0)).expect_err("write error");
            assert_eq!(e.to_string(), "disk full");
        }
    }

    #[test]
    fn damaged_table_files_are_refused() {
        let mut good = Vec::new();
        good.extend(MAGIC);
        good.extend(1_u64.to_le_bytes());
        good.extend(2_u32.to_le_bytes());
        good.extend(16_u32.to_le_bytes());
        good.extend(b"time,v(out)     ");
        good.extend([0.5_f64, 1.25].iter().flat_map(|v| v.to_le_bytes()));
        let run = |b: &[u8]| {
            let mut out = Vec::new();
            Stored::open(b, b.len() as u64)
                .and_then(|t| t.write_csv(None, &mut out))
                .map(|()| String::from_utf8(out).expect("UTF-8"))
                .map_err(|e| e.to_string())
        };
        assert_eq!(run(&good).as_deref(), Ok("time,v(out)\n0.5,1.25\n"));
        let damaged = "table file is damaged or incomplete";
        assert_eq!(run(&good[..good.len() - 1]).unwrap_err(), damaged);
        let mut huge = good.clone();
        huge[8..16].fill(0xff);
        assert_eq!(run(&huge).unwrap_err(), damaged);
        let mut no_columns = good.clone();
        no_columns[16] = 0;
        assert_eq!(run(&no_columns).unwrap_err(), damaged);
        assert_eq!(
            run(b"time,v(out)\n").unwrap_err(),
            "not a LoHuWiKa table file"
        );
        assert_eq!(run(b"").unwrap_err(), "not a LoHuWiKa table file");
    }
}

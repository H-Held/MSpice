// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! CSV output of `lohuwika run`: numbers are written with C's `%.10g`.
//!
//! Rows are formatted in blocks by several threads and written in order; the number of
//! blocks in flight is bounded. The text does not depend on the number of threads.

use std::fmt::{self, Write as _};
use std::io::{self, Write};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Mutex;

use lohuwika_core::sim::circuit::SimResult;

/// Significant digits of the CSV numbers (C `%.10g`).
const PRECISION: i32 = 10;

/// Stack buffer for the intermediate formatting of one number (no heap allocation).
struct Scratch {
    data: [u8; 64],
    len: usize,
}

impl Scratch {
    fn new() -> Self {
        Self {
            data: [0; 64],
            len: 0,
        }
    }

    fn as_str(&self) -> &str {
        // Only ASCII is ever written (numbers and punctuation of `format!`).
        std::str::from_utf8(&self.data[..self.len]).unwrap_or("")
    }
}

impl fmt::Write for Scratch {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let bytes = s.as_bytes();
        let room = self.data.len() - self.len;
        let take = bytes.len().min(room);
        self.data[self.len..self.len + take].copy_from_slice(&bytes[..take]);
        self.len += take;
        Ok(())
    }
}

/// Append C `printf("%.10g", v)` to `out`: exponent form when the decimal exponent is below
/// -4 or at least 10, trailing zeros removed, `inf`, `-inf`, `nan` and signed zero as in C.
pub fn push_g10(out: &mut String, v: f64) {
    push_g(out, v, PRECISION);
}

/// C `printf("%.*g", precision, v)`; see [`push_g10`].
pub(crate) fn push_g(out: &mut String, v: f64, precision: i32) {
    if v.is_nan() {
        out.push_str(if v.is_sign_negative() { "-nan" } else { "nan" });
        return;
    }
    if v.is_infinite() {
        out.push_str(if v < 0.0 { "-inf" } else { "inf" });
        return;
    }
    if v == 0.0 {
        out.push_str(if v.is_sign_negative() { "-0" } else { "0" });
        return;
    }
    // The exponent after rounding to precision digits decides the notation.
    let mut sci = Scratch::new();
    // Writing to a fixed buffer cannot fail; the buffer is large enough for any f64.
    let _ = write!(sci, "{:.*e}", (precision - 1) as usize, v);
    let text = sci.as_str();
    let Some((mantissa, exp)) = text.split_once('e') else {
        out.push_str(text);
        return;
    };
    let x: i32 = exp.parse().unwrap_or(0);
    if !(-4..precision).contains(&x) {
        out.push_str(strip_zeros(mantissa));
        out.push('e');
        out.push(if x < 0 { '-' } else { '+' });
        let digits = x.unsigned_abs();
        if digits < 10 {
            out.push('0');
        }
        let _ = write!(out, "{digits}");
        return;
    }
    let decimals = (precision - 1 - x) as usize;
    let mut fixed = Scratch::new();
    let _ = write!(fixed, "{v:.decimals$}");
    out.push_str(strip_zeros(fixed.as_str()));
}

/// Powers of five up to `5^32`: the product with a 53-bit mantissa fits 128 bits.
const POW5: [u128; 33] = {
    let mut p = [1_u128; 33];
    let mut i = 1;
    while i < p.len() {
        p[i] = p[i - 1] * 5;
        i += 1;
    }
    p
};

/// `v > 0` as `q * 10^(x - 9)` with `10^9 <= q < 10^10`, correctly rounded, in exact integer
/// arithmetic. `None` outside about `1e-23..1e10`, for subnormal numbers and for ties: the
/// caller uses the general way then.
fn ten_digits(v: f64) -> Option<(u64, i32)> {
    const LOW: u128 = 1_000_000_000;
    let bits = v.to_bits();
    let biased = ((bits >> 52) & 0x7ff) as i32;
    if biased == 0 {
        return None;
    }
    let mantissa = u128::from((bits & ((1 << 52) - 1)) | (1 << 52));
    // v = mantissa * 2^e; floor(log10 v) is `x` or `x + 1`.
    let e = biased - 1075;
    let mut x = ((biased - 1023) * 1233) >> 12;
    loop {
        let k = usize::try_from(9 - x).ok()?;
        let n = mantissa * *POW5.get(k)?;
        // v * 10^k = n * 2^-s
        let s = -(e + k as i32);
        let (q, rest, half) = if s > 0 {
            (n >> s, n & ((1_u128 << s) - 1), 1_u128 << (s - 1))
        } else {
            (n << -s, 0, 1)
        };
        if q >= 10 * LOW {
            x += 1;
            continue;
        }
        if q < LOW || rest == half {
            return None;
        }
        let q = q + u128::from(rest > half);
        return Some(if q == 10 * LOW {
            (LOW as u64, x + 1)
        } else {
            (q as u64, x)
        });
    }
}

/// [`push_g10`] for a byte buffer: the same text, about ten times faster for ordinary values.
fn write_g10(out: &mut Vec<u8>, v: f64) {
    if v == 0.0 {
        out.extend_from_slice(if v.is_sign_negative() { b"-0" } else { b"0" });
        return;
    }
    let digits = if v.is_finite() {
        ten_digits(v.abs())
    } else {
        None
    };
    let Some((mut q, x)) = digits else {
        let mut text = String::new();
        push_g10(&mut text, v);
        out.extend_from_slice(text.as_bytes());
        return;
    };
    let mut d = [b'0'; 10];
    for c in d.iter_mut().rev() {
        *c = b'0' + (q % 10) as u8;
        q /= 10;
    }
    let used = d.iter().rposition(|&c| c != b'0').map_or(1, |p| p + 1);
    if v < 0.0 {
        out.push(b'-');
    }
    if (0..PRECISION).contains(&x) {
        let whole = x as usize + 1;
        out.extend_from_slice(&d[..whole]);
        if used > whole {
            out.push(b'.');
            out.extend_from_slice(&d[whole..used]);
        }
    } else if (-4..0).contains(&x) {
        out.extend_from_slice(&b"0.000"[..(1 - x) as usize]);
        out.extend_from_slice(&d[..used]);
    } else {
        out.push(d[0]);
        if used > 1 {
            out.push(b'.');
            out.extend_from_slice(&d[1..used]);
        }
        // `ten_digits` gives -23 <= x < 11: two digits.
        out.extend_from_slice(if x < 0 { b"e-" } else { b"e+" });
        let a = x.unsigned_abs() as u8;
        out.extend_from_slice(&[b'0' + a / 10, b'0' + a % 10]);
    }
}

/// C `printf("%.10g", v)` as a new string (see [`push_g10`]).
///
/// ```
/// use lohuwika_cli::format_g10;
/// assert_eq!(format_g10(0.001), "0.001");
/// assert_eq!(format_g10(1e-5), "1e-05");
/// assert_eq!(format_g10(1.0 / 3.0), "0.3333333333");
/// assert_eq!(format_g10(-2.5e12), "-2.5e+12");
/// ```
#[must_use]
pub fn format_g10(v: f64) -> String {
    let mut s = String::new();
    push_g10(&mut s, v);
    s
}

/// Remove trailing zeros of a decimal fraction, and the point when nothing follows it.
fn strip_zeros(s: &str) -> &str {
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.')
    } else {
        s
    }
}

/// Header line: `time`, the node voltages (without ground), then the probed currents.
pub(crate) fn header(nodes: &[String], currents: &[String]) -> String {
    let mut header = String::from("time");
    for name in nodes.iter().skip(1) {
        header.push_str(&format!(",v({name})"));
    }
    for c in currents {
        header.push(',');
        header.push_str(c);
    }
    header.push('\n');
    header
}

/// Write the result as CSV: `time`, the node voltages (without ground), then the probed
/// currents. Samples before `start` are skipped.
///
/// # Errors
/// Any error of the writer.
pub fn write_csv(r: &SimResult, start: f64, out: &mut dyn Write) -> io::Result<()> {
    out.write_all(header(&r.nodes, &r.currents).as_bytes())?;
    let mut text = Vec::new();
    for s in &r.samples {
        if s.time < start {
            continue;
        }
        text.clear();
        write_g10(&mut text, s.time);
        for v in s.volts.iter().skip(1).chain(&s.amps) {
            text.push(b',');
            write_g10(&mut text, *v);
        }
        text.push(b'\n');
        out.write_all(&text)?;
    }
    Ok(())
}

/// Values per block: about 100 KiB of text.
const BLOCK_VALUES: usize = 8192;

/// Rows of equal length, flat, and their text.
#[derive(Default)]
struct Block {
    index: usize,
    columns: usize,
    values: Vec<f64>,
    text: Vec<u8>,
}

impl Block {
    /// Fill `text`, unless another thread did it already.
    fn format(&mut self) {
        if !self.text.is_empty() {
            return;
        }
        for row in self.values.chunks_exact(self.columns.max(1)) {
            for (i, v) in row.iter().enumerate() {
                if i > 0 {
                    self.text.push(b',');
                }
                write_g10(&mut self.text, *v);
            }
            self.text.push(b'\n');
        }
    }
}

/// Collects rows into blocks; `deliver` takes a full block and gives an empty one back.
pub(crate) struct RowSender<'s> {
    start: f64,
    block: Block,
    deliver: &'s mut dyn FnMut(Block) -> Block,
}

impl RowSender<'_> {
    /// Add a row (`row[0]` is the time); rows before `start` are skipped.
    pub(crate) fn push(&mut self, row: &[f64]) {
        if row.first().is_some_and(|&t| t < self.start) {
            return;
        }
        self.block.columns = row.len();
        self.block.values.extend_from_slice(row);
        if self.block.values.len() >= BLOCK_VALUES {
            let index = self.block.index;
            self.block = (self.deliver)(std::mem::take(&mut self.block));
            self.block.values.clear();
            self.block.text.clear();
            self.block.index = index + 1;
        }
    }
}

/// Run `produce` with a [`RowSender`] and write its rows to `out` in order, with at most
/// `threads` threads: the caller, one that writes and the others that format. They start when
/// a block is full and none is free, so a small run starts none. Waits only when every block
/// is in flight. Returns the value of `produce` and the result of the writer.
pub(crate) fn stream_rows<T>(
    out: &mut (dyn Write + Send),
    start: f64,
    threads: usize,
    produce: impl FnOnce(&mut RowSender<'_>) -> T,
) -> (T, io::Result<()>) {
    if threads <= 1 {
        return write_rows(out, start, produce);
    }
    let (full_tx, full_rx) = channel::<Block>();
    let (text_tx, text_rx) = channel::<Block>();
    let (free_tx, free_rx) = channel::<Block>();
    let full_rx = &Mutex::new(full_rx);
    let mut target = Some((out, text_rx, free_tx));
    std::thread::scope(|scope| {
        let mut writer = None;
        // Threads that may still start, without the caller and the writer.
        let mut idle = threads - 2;
        // Blocks that may still be created: bounds the memory.
        let mut spare = 4 * threads;
        let mut deliver = |full: Block| {
            let free = free_rx.try_recv().ok();
            if free.is_none() {
                if let Some((out, text, free)) = target.take() {
                    writer = Some(scope.spawn(move || write_in_order(out, &text, &free)));
                }
                if idle > 0 {
                    idle -= 1;
                    let tx = text_tx.clone();
                    scope.spawn(move || format_blocks(full_rx, &tx));
                }
            }
            // With two threads the writer formats too.
            let next = if threads == 2 { &text_tx } else { &full_tx };
            let _ = next.send(full);
            free.unwrap_or_else(|| {
                if spare > 0 {
                    spare -= 1;
                    Block::default()
                } else {
                    free_rx.recv().unwrap_or_default()
                }
            })
        };
        let mut rows = RowSender {
            start,
            block: Block::default(),
            deliver: &mut deliver,
        };
        let value = produce(&mut rows);
        let mut last = rows.block;
        // Ends the formatting threads, and with them the writer.
        drop(full_tx);
        last.format();
        let written = match (writer, target) {
            (Some(writer), _) => {
                let _ = text_tx.send(last);
                drop(text_tx);
                writer
                    .join()
                    .unwrap_or_else(|_| Err(io::Error::other("CSV writer thread failed")))
            }
            (None, Some((out, ..))) => out.write_all(&last.text).and_then(|()| out.flush()),
            (None, None) => Ok(()),
        };
        (value, written)
    })
}

/// [`stream_rows`] on the calling thread alone.
fn write_rows<T>(
    out: &mut (dyn Write + Send),
    start: f64,
    produce: impl FnOnce(&mut RowSender<'_>) -> T,
) -> (T, io::Result<()>) {
    let mut written = Ok(());
    let mut deliver = |mut block: Block| {
        if written.is_ok() {
            block.format();
            written = out.write_all(&block.text);
        }
        block
    };
    let mut rows = RowSender {
        start,
        block: Block::default(),
        deliver: &mut deliver,
    };
    let value = produce(&mut rows);
    let last = rows.block;
    deliver(last);
    (value, written.and_then(|()| out.flush()))
}

/// Body of a formatting thread.
fn format_blocks(full: &Mutex<Receiver<Block>>, text: &Sender<Block>) {
    loop {
        let next = match full.lock() {
            Ok(rx) => rx.recv(),
            Err(_) => return,
        };
        let Ok(mut block) = next else { return };
        block.format();
        if text.send(block).is_err() {
            return;
        }
    }
}

/// Write the blocks of `text` to `out` by index and hand them back. After a write error the
/// remaining blocks are only handed back, so the sender never waits for ever.
fn write_in_order(
    out: &mut (dyn Write + Send),
    text: &Receiver<Block>,
    free: &Sender<Block>,
) -> io::Result<()> {
    let mut waiting: Vec<Block> = Vec::new();
    let mut next = 0;
    let mut result = Ok(());
    for block in text {
        waiting.push(block);
        while let Some(at) = waiting.iter().position(|b| b.index == next) {
            let mut block = waiting.swap_remove(at);
            if result.is_ok() {
                block.format();
                result = out.write_all(&block.text);
            }
            next += 1;
            let _ = free.send(block);
        }
    }
    result.and_then(|()| out.flush())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fast(v: f64) -> String {
        let mut b = Vec::new();
        write_g10(&mut b, v);
        String::from_utf8(b).expect("ASCII")
    }

    /// The fast formatter gives the text of [`format_g10`] for random bits, random decimal
    /// magnitudes, powers of ten and their neighbours, ties and special values.
    #[test]
    // Test inputs only: both sides get the same value (LoHuWiKa#009 R3).
    #[allow(clippy::disallowed_methods)]
    fn fast_numbers_equal_the_general_ones() {
        let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let check = |v: f64| assert_eq!(fast(v), format_g10(v), "{v:e}");
        for i in 0..400_000 {
            let r = next();
            check(f64::from_bits(r));
            let unit = (r >> 11) as f64 / (1_u64 << 53) as f64;
            check((unit - 0.5) * 10_f64.powi(i % 40 - 26));
            // Few digits: zeros to strip, and ties at the 11th digit.
            check((r % 1_000_000) as f64 / 8192.0 * 10_f64.powi(i % 9 - 2));
        }
        for x in -30..20 {
            let p = 10_f64.powi(x);
            for v in [
                p,
                p * (1.0 - 1e-16),
                p * (1.0 + 3e-16),
                p * 0.999_999_999_95,
            ] {
                check(v);
                check(-v);
            }
        }
        for v in [
            0.0,
            -0.0,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NAN,
            f64::MAX,
            5e-324,
        ] {
            check(v);
        }
        for v in [
            12_345_678.125,
            12_345_678.375,
            1_234_567_890.5,
            1_234_567_891.5,
        ] {
            check(v);
        }
    }

    // Test inputs only: both sides get the same value (LoHuWiKa#009 R3).
    #[allow(clippy::disallowed_methods)]
    fn rows(n: usize) -> Vec<[f64; 3]> {
        (0..n)
            .map(|i| [i as f64 * 1e-6, (i as f64 * 0.1).sin(), -(i as f64) * 1e-9])
            .collect()
    }

    /// Every thread count writes the same text, in order, without the rows before `start`.
    #[test]
    fn streamed_text_does_not_depend_on_threads() {
        let rows = rows(50_000);
        let mut want = String::new();
        for r in rows.iter().filter(|r| r[0] >= 1e-3) {
            let cells: Vec<String> = r.iter().map(|&v| format_g10(v)).collect();
            want.push_str(&cells.join(","));
            want.push('\n');
        }
        for threads in [1, 2, 3, 4, 12] {
            let mut out = Vec::new();
            let ((), done) = stream_rows(&mut out, 1e-3, threads, |s| {
                rows.iter().for_each(|r| s.push(r));
            });
            done.expect("write to memory");
            assert!(out == want.as_bytes(), "threads {threads}");
        }
    }

    /// A failing writer ends with its error; the sender does not hang on full buffers.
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
        let rows = rows(200_000);
        let ((), done) = stream_rows(&mut Full(0), 0.0, 2, |s| {
            rows.iter().for_each(|r| s.push(r));
        });
        assert_eq!(done.expect_err("write error").to_string(), "disk full");
    }
}

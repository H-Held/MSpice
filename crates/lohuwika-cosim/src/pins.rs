// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Pin signals of the engine: output events as drive segments (R3, R5 out), threshold
//! crossings with hysteresis (R4) and UART decoding (R5 in) of input pins.

use lohuwika_core::sim::circuit::DriveSegment;

use crate::protocol::{Pulses, Pwm, Uart, UartFormat};

/// Start time of bit `k` of a UART frame, ps after the start bit:
/// `floor(k * 10^12 / baud)` (frame length as `frame_ps` of DRAFT section 7).
#[must_use]
pub fn bit_offset_ps(k: u64, baud: u64) -> u64 {
    (u128::from(k) * 1_000_000_000_000 / u128::from(baud.max(1))) as u64
}

/// Frame length `frame_ps` (DRAFT section 7).
#[must_use]
pub fn frame_ps(format: UartFormat, baud: u64) -> u64 {
    bit_offset_ps(format.frame_bits(), baud)
}

/// Bits of one frame in order: start 0, 8 data bits LSB first, parity, stop 1.
#[must_use]
pub fn frame_levels(byte: u8, format: UartFormat) -> Vec<bool> {
    let mut bits = vec![false];
    for k in 0..8 {
        bits.push(byte >> k & 1 == 1);
    }
    let ones = byte.count_ones();
    match format {
        UartFormat::E1 => bits.push(ones % 2 == 1),
        UartFormat::O1 => bits.push(ones % 2 == 0),
        UartFormat::N1 | UartFormat::N2 => {}
    }
    bits.push(true);
    if format == UartFormat::N2 {
        bits.push(true);
    }
    bits
}

/// `uart` output: bytes back to back from `t`, line high (idle) afterwards.
#[must_use]
pub fn uart_segment(u: &Uart) -> DriveSegment {
    let mut items = Vec::new();
    let frame = frame_ps(u.format, u.baud);
    for &byte in &u.data {
        let levels = frame_levels(byte, u.format);
        for (k, &level) in levels.iter().enumerate() {
            let a = bit_offset_ps(k as u64, u.baud);
            // The last bit runs to the frame end (frame_ps), the next byte starts there.
            let b = if k + 1 == levels.len() {
                frame
            } else {
                bit_offset_ps(k as u64 + 1, u.baud)
            };
            items.push((level, b - a));
        }
    }
    DriveSegment::pattern(u.t, items, false, true)
}

/// `pwm` output: segment of `pin` and, with `pin_n`, of the complementary pin. Turn-on
/// edges of both pins are delayed by `dead_ps` (assumption, the draft does not place the
/// dead time).
#[must_use]
pub fn pwm_segments(p: &Pwm) -> (DriveSegment, Option<DriveSegment>) {
    let (on, off) = (p.active_high, !p.active_high);
    let (period, high, dead) = (p.period_ps, p.high_ps, p.dead_ps);
    let main = if high == 0 {
        DriveSegment::level(p.t, off)
    } else if high == period && dead == 0 {
        DriveSegment::level(p.t, on)
    } else {
        let mut items = Vec::new();
        if dead > 0 {
            items.push((off, dead.min(high)));
        }
        if high > dead {
            items.push((on, high - dead));
        }
        if period > high {
            items.push((off, period - high));
        }
        DriveSegment::pattern(p.t, items, true, off)
    };
    let comp = p.pin_n.as_ref().map(|_| {
        let first = (high + dead).min(period);
        if first >= period {
            DriveSegment::level(p.t, off)
        } else if first == 0 {
            DriveSegment::level(p.t, on)
        } else {
            DriveSegment::pattern(p.t, vec![(off, first), (on, period - first)], true, off)
        }
    });
    (main, comp)
}

/// `pulses` output.
#[must_use]
pub fn pulses_segment(p: &Pulses) -> DriveSegment {
    DriveSegment::pattern(p.t, p.items.clone(), false, p.idle)
}

/// Threshold detector with hysteresis of one input pin (R4): level 0 to 1 when the voltage
/// reaches `high`, 1 to 0 when it reaches `low`. The crossing time is interpolated
/// linearly between two samples, so its error is at most one step.
#[derive(Debug, Clone, PartialEq)]
pub struct Detector {
    low: f64,
    high: f64,
    level: bool,
    prev: Option<(f64, f64)>,
}

impl Detector {
    #[must_use]
    pub fn new(low: f64, high: f64) -> Self {
        Self {
            low,
            high,
            level: false,
            prev: None,
        }
    }

    /// Current level.
    #[must_use]
    pub fn level(&self) -> bool {
        self.level
    }

    /// Take the next sample `(t, v)`; returns a crossing `(time, new level)`. The first
    /// sample sets the start level (high only at or above `high`) without a crossing.
    pub fn sample(&mut self, t: f64, v: f64) -> Option<(f64, bool)> {
        let Some((t0, v0)) = self.prev.replace((t, v)) else {
            self.level = v >= self.high;
            return None;
        };
        let (target, rising) = if self.level {
            (self.low, false)
        } else {
            (self.high, true)
        };
        let crossed = if rising { v >= target } else { v <= target };
        if !crossed {
            return None;
        }
        self.level = rising;
        let tc = if v == v0 || t <= t0 {
            t
        } else {
            (t0 + (target - v0) / (v - v0) * (t - t0)).clamp(t0, t)
        };
        Some((tc, rising))
    }
}

/// UART receiver of an input pin with `uart_baud` (R5): decodes the level changes of its
/// [`Detector`]. Bits are read in the middle of each bit time from the falling start edge.
#[derive(Debug, Clone, PartialEq)]
pub struct UartRx {
    baud: u64,
    format: UartFormat,
    /// Level changes `(t, level)` since the open frame started; the line level before.
    line: bool,
    changes: Vec<(f64, bool)>,
    /// Start of the open frame (seconds).
    start: Option<f64>,
}

/// Result of [`UartRx::poll`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RxByte {
    /// Good byte at start time `t` (seconds as bits of f64 for `Eq`).
    Byte(u64, u8),
    /// Stop bit low or parity wrong: byte dropped.
    Bad(u64),
}

impl UartRx {
    #[must_use]
    pub fn new(baud: u64, format: UartFormat, line: bool) -> Self {
        Self {
            baud,
            format,
            line,
            changes: Vec::new(),
            start: None,
        }
    }

    fn bit_s(&self) -> f64 {
        1.0 / self.baud as f64
    }

    /// Time of the stop bit sample of the open frame, if any (seconds).
    #[must_use]
    pub fn frame_end(&self) -> Option<f64> {
        self.start
            .map(|s| s + (self.format.frame_bits() as f64 - 0.5) * self.bit_s())
    }

    /// A level change of the line.
    pub fn change(&mut self, t: f64, level: bool) {
        if self.start.is_none() {
            if self.line && !level {
                self.start = Some(t);
                self.changes.clear();
            }
            self.line = level;
            return;
        }
        self.changes.push((t, level));
    }

    fn level_at(&self, t: f64) -> bool {
        let mut level = false;
        for &(tc, l) in &self.changes {
            if tc <= t {
                level = l;
            }
        }
        level
    }

    /// Decode the open frame if the line is known up to `now` past its stop bit.
    pub fn poll(&mut self, now: f64) -> Option<RxByte> {
        let start = self.start?;
        let end = self.frame_end()?;
        if now < end {
            return None;
        }
        let bit = self.bit_s();
        let sample = |k: u64| start + (k as f64 + 0.5) * bit;
        let mut byte = 0_u8;
        for k in 0..8 {
            if self.level_at(sample(k + 1)) {
                byte |= 1 << k;
            }
        }
        let mut good = true;
        let mut next = 9;
        if matches!(self.format, UartFormat::E1 | UartFormat::O1) {
            let parity = self.level_at(sample(9));
            let ones = byte.count_ones() + u32::from(parity);
            good &= (self.format == UartFormat::E1) == (ones % 2 == 0);
            next = 10;
        }
        good &= self.level_at(sample(next));
        if self.format == UartFormat::N2 {
            good &= self.level_at(sample(next + 1));
        }
        // Changes after the stop sample belong to the line again.
        let rest: Vec<(f64, bool)> = self.changes.iter().copied().filter(|c| c.0 > end).collect();
        self.line = self.level_at(end);
        self.start = None;
        self.changes.clear();
        for (t, l) in rest {
            self.change(t, l);
        }
        let t = start.to_bits();
        Some(if good {
            RxByte::Byte(t, byte)
        } else {
            RxByte::Bad(t)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uart_frame_of_a() {
        // 'A' = 0x41: start 0, data 1 0 0 0 0 0 1 0, stop 1.
        assert_eq!(
            frame_levels(0x41, UartFormat::N1),
            [false, true, false, false, false, false, false, true, false, true]
        );
        assert_eq!(frame_ps(UartFormat::N1, 115_200), 86_805_555);
        let seg = uart_segment(&Uart {
            t: 1000,
            pin: "TX".into(),
            baud: 115_200,
            format: UartFormat::N1,
            data: vec![0x41, 0x42],
        });
        let total: u64 = seg.items.iter().map(|i| i.1).sum();
        assert_eq!(total, 2 * 86_805_555);
        assert_eq!(seg.items[0], (false, 8_680_555));
    }

    #[test]
    fn detector_hysteresis() {
        let mut d = Detector::new(1.0, 2.0);
        assert_eq!(d.sample(0.0, 0.0), None);
        assert_eq!(d.sample(1.0, 1.5), None);
        assert_eq!(d.sample(2.0, 2.5), Some((1.5, true)));
        // Back inside the band: no change.
        assert_eq!(d.sample(3.0, 1.2), None);
        assert_eq!(d.sample(4.0, 0.8), Some((3.5, false)));
        // Start above the high threshold: level 1 without a crossing.
        let mut h = Detector::new(1.0, 2.0);
        assert_eq!(h.sample(0.0, 3.0), None);
        assert!(h.level());
    }

    #[test]
    fn rx_decodes_its_own_segment() {
        let baud = 115_200;
        for (format, byte) in [
            (UartFormat::N1, 0x41),
            (UartFormat::E1, 0x7e),
            (UartFormat::O1, 0x00),
            (UartFormat::N2, 0xff),
        ] {
            let mut rx = UartRx::new(baud, format, true);
            let levels = frame_levels(byte, format);
            let mut last = true;
            let t0 = 1e-3;
            for (k, &l) in levels.iter().enumerate() {
                if l != last {
                    rx.change(
                        t0 + crate::pins::bit_offset_ps(k as u64, baud) as f64 / 1e12,
                        l,
                    );
                    last = l;
                }
            }
            assert_eq!(rx.poll(t0), None, "frame not complete");
            assert_eq!(
                rx.poll(1.0),
                Some(RxByte::Byte(t0.to_bits(), byte)),
                "{format:?}"
            );
        }
        // Stop bit low: dropped.
        let mut rx = UartRx::new(baud, UartFormat::N1, true);
        rx.change(0.0, false);
        assert_eq!(rx.poll(1.0), Some(RxByte::Bad(0f64.to_bits())));
    }
}

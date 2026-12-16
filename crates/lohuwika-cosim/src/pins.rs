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
/// dead time). `high_ps` 0 and `period_ps` have no edges, so both levels are constant.
#[must_use]
pub fn pwm_segments(p: &Pwm) -> (DriveSegment, Option<DriveSegment>) {
    let (on, off) = (p.active_high, !p.active_high);
    let (period, high, dead) = (p.period_ps, p.high_ps, p.dead_ps);
    let main = if high == 0 {
        DriveSegment::level(p.t, off)
    } else if high == period {
        DriveSegment::level(p.t, on)
    } else {
        let mut items = Vec::new();
        if dead > 0 {
            items.push((off, dead.min(high)));
        }
        if high > dead {
            items.push((on, high - dead));
        }
        items.push((off, period - high));
        DriveSegment::pattern(p.t, items, true, off)
    };
    let comp = p.pin_n.as_ref().map(|_| {
        let first = (high + dead).min(period);
        if high == 0 {
            DriveSegment::level(p.t, on)
        } else if first >= period {
            DriveSegment::level(p.t, off)
        } else {
            DriveSegment::pattern(p.t, vec![(off, first), (on, period - first)], true, off)
        }
    });
    (main, comp)
}

/// Last time up to `t` at which a pin with the segments `segs` was at `level`: `t` when it
/// is there just before `t`, else the end of that time.
fn last_at(segs: &[DriveSegment], level: bool, t: u64) -> Option<u64> {
    let mut end = t;
    for s in segs.iter().rev() {
        if s.start_ps >= end {
            continue;
        }
        let period: u64 = s.items.iter().map(|i| i.1).sum();
        // Periods completed before the one that runs just before `end`; none when constant.
        if let Some(periods) = (end - s.start_ps - 1).checked_div(period) {
            // Start of the running period, then the one before it.
            let first = s.start_ps + periods * period;
            for from in [Some(first), first.checked_sub(period)] {
                let Some(mut a) = from.filter(|&f| f >= s.start_ps) else {
                    continue;
                };
                let mut last = None;
                for &(l, d) in &s.items {
                    if l == level && a < end {
                        last = Some((a + d).min(end));
                    }
                    a += d;
                }
                if last.is_some() {
                    return last;
                }
            }
        } else if s.idle == level {
            return Some(end);
        }
        end = s.start_ps;
    }
    None
}

/// Running `pwm` of a pin pair: what the next one needs to keep the dead time.
#[derive(Debug, Clone, PartialEq)]
pub struct PwmRun {
    /// Segments of `pin` and `pin_n`.
    pub segs: [Vec<DriveSegment>; 2],
    /// Level of an active pin.
    active: bool,
    /// Last time each pin was active before `segs`.
    off: [Option<u64>; 2],
}

impl PwmRun {
    /// Segments of `p`, a message with `pin_n`, after `before` on the same two pins
    /// (LoHuWiKa#149). A pin that turns on does so at least `dead_ps` after the other one
    /// turned off. A pattern starts with the dead time anyway; only a constant active level
    /// has to wait. After a change of the polarity nothing waits: "turned off" is another level
    /// then (LoHuWiKa#158). `None` without `pin_n`.
    #[must_use]
    pub fn next(p: &Pwm, before: Option<&PwmRun>) -> Option<Self> {
        let (main, comp) = pwm_segments(p);
        let before = before.filter(|b| b.active == p.active_high);
        let off = before.map_or([None; 2], |b| {
            [0, 1].map(|k| last_at(&b.segs[k], b.active, p.t).or(b.off[k]))
        });
        let mut segs = [vec![main], vec![comp?]];
        for (k, seg) in segs.iter_mut().enumerate() {
            let constant_on = seg[0].items.is_empty() && seg[0].idle == p.active_high;
            let on_already = off[k] == Some(p.t);
            let from = off[1 - k].map_or(p.t, |t| t + p.dead_ps);
            if constant_on && !on_already && from > p.t {
                *seg = vec![
                    DriveSegment::level(p.t, !p.active_high),
                    DriveSegment::level(from, p.active_high),
                ];
            }
        }
        Some(Self {
            segs,
            active: p.active_high,
            off,
        })
    }

    /// The same run with the roles of the two pins exchanged.
    #[must_use]
    pub fn swapped(&self) -> Self {
        let [main, comp] = self.segs.clone();
        Self {
            segs: [comp, main],
            active: self.active,
            off: [self.off[1], self.off[0]],
        }
    }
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

    fn pwm(period_ps: u64, high_ps: u64, dead_ps: u64, active_high: bool) -> Pwm {
        Pwm {
            t: 7,
            channel: "t1".into(),
            pin: "A".into(),
            pin_n: Some("B".into()),
            period_ps,
            high_ps,
            dead_ps,
            active_high,
        }
    }

    /// Level of `seg` during the picosecond `k` after its start. Times stay far below
    /// 2^53 ps, so half picoseconds are exact enough.
    fn level_in(seg: &DriveSegment, k: u64) -> bool {
        seg.level_at(((seg.start_ps + k) as f64 + 0.5) / 1e12)
            .expect("after the start")
    }

    // LoHuWiKa#145 R1, R2: DRAFT 9.6, no edge at 0 % and 100 % for every valid dead time.
    #[test]
    fn pwm_limits_are_constant_with_dead_time() {
        for active in [true, false] {
            for dead in [0, 1, 10, 49, 50] {
                let (main, comp) = pwm_segments(&pwm(100, 100, dead, active));
                assert_eq!(main, DriveSegment::level(7, active), "100 %, dead {dead}");
                assert_eq!(comp, Some(DriveSegment::level(7, !active)));
                let (main, comp) = pwm_segments(&pwm(100, 0, dead, active));
                assert_eq!(main, DriveSegment::level(7, !active), "0 %, dead {dead}");
                assert_eq!(comp, Some(DriveSegment::level(7, active)));
            }
        }
        // Without `pin_n` there is no second segment.
        let mut p = pwm(100, 100, 10, true);
        p.pin_n = None;
        assert_eq!(pwm_segments(&p), (DriveSegment::level(7, true), None));
    }

    // LoHuWiKa#145 R3 (negative): next to the limits the dead time stays, also when it is
    // longer than the on or the off time. Expected segments written down from `8c6a38c`.
    #[test]
    fn pwm_next_to_the_limits_keeps_the_dead_time() {
        let pat = |items: &[(bool, u64)]| DriveSegment::pattern(7, items.to_vec(), true, false);
        for (high, main, comp) in [
            (
                99,
                pat(&[(false, 10), (true, 89), (false, 1)]),
                DriveSegment::level(7, false),
            ),
            (
                90,
                pat(&[(false, 10), (true, 80), (false, 10)]),
                DriveSegment::level(7, false),
            ),
            (
                89,
                pat(&[(false, 10), (true, 79), (false, 11)]),
                pat(&[(false, 99), (true, 1)]),
            ),
            (
                50,
                pat(&[(false, 10), (true, 40), (false, 50)]),
                pat(&[(false, 60), (true, 40)]),
            ),
            (
                11,
                pat(&[(false, 10), (true, 1), (false, 89)]),
                pat(&[(false, 21), (true, 79)]),
            ),
            (
                10,
                pat(&[(false, 10), (false, 90)]),
                pat(&[(false, 20), (true, 80)]),
            ),
            (
                1,
                pat(&[(false, 1), (false, 99)]),
                pat(&[(false, 11), (true, 89)]),
            ),
        ] {
            let got = pwm_segments(&pwm(100, high, 10, true));
            assert_eq!(got, (main, Some(comp)), "high {high}");
        }
    }

    // LoHuWiKa#145: every period up to 12 ps with every valid duty and dead time: the pins
    // are never active together, and between the turn-off of one pin and the turn-on of the
    // other lie at least `dead_ps`.
    #[test]
    fn pwm_pins_are_never_active_together() {
        for period in 1..=12_u64 {
            for high in 0..=period {
                for dead in 0..=period / 2 {
                    for active in [true, false] {
                        let what = format!("{period} {high} {dead} {active}");
                        let (main, comp) = pwm_segments(&pwm(period, high, dead, active));
                        let comp = comp.expect("pin_n is set");
                        assert_eq!(main.problem(), None, "{what}");
                        assert_eq!(comp.problem(), None, "{what}");
                        // Last active pin and the end of its active time.
                        let mut last: Option<(bool, u64)> = None;
                        for k in 0..3 * period {
                            let a = level_in(&main, k) == active;
                            let b = level_in(&comp, k) == active;
                            assert!(!(a && b), "both active: {what}, ps {k}");
                            if a || b {
                                if let Some((pin, end)) = last {
                                    assert!(pin == a || k - end >= dead, "{what}, ps {k}");
                                }
                                last = Some((a, k + 1));
                            }
                        }
                    }
                }
            }
        }
    }

    /// Level of a pin with the segments `segs` during the picosecond from `t`.
    fn level_of(segs: &[DriveSegment], t: u64) -> Option<bool> {
        let s = segs.iter().rev().find(|s| s.start_ps <= t)?;
        Some(level_in(s, t - s.start_ps))
    }

    fn at(t: u64, p: Pwm) -> Pwm {
        Pwm { t, ..p }
    }

    // LoHuWiKa#149 C1, C2, C4 and the edge cases. Period 100, dead time 10: `pin` is on from
    // 10 to 50, `pin_n` from 60 to 100.
    #[test]
    fn pwm_change_to_a_limit_waits_for_the_dead_time() {
        let half = PwmRun::next(&at(1000, pwm(100, 50, 10, true)), None).expect("pin_n is set");
        let next = |t, high, dead| {
            let p = at(t, pwm(100, high, dead, true));
            PwmRun::next(&p, Some(&half)).expect("pin_n is set").segs
        };
        let wait = |t, from| {
            vec![
                DriveSegment::level(t, false),
                DriveSegment::level(from, true),
            ]
        };
        let now = |t, level| vec![DriveSegment::level(t, level)];
        // C1: `pin_n` is on at 1180; C2: `pin` is on at 1130.
        assert_eq!(next(1180, 100, 10), [wait(1180, 1190), now(1180, false)]);
        assert_eq!(next(1130, 0, 10), [now(1130, false), wait(1130, 1140)]);
        // C4: the pin is on already, also with a longer dead time.
        assert_eq!(next(1130, 100, 10), [now(1130, true), now(1130, false)]);
        assert_eq!(next(1112, 100, 50), [now(1112, true), now(1112, false)]);
        assert_eq!(next(1180, 0, 10), [now(1180, false), now(1180, true)]);
        // Inside the dead time from 1150 to 1160: only the rest of it; the new one counts.
        assert_eq!(next(1153, 0, 10), [now(1153, false), wait(1153, 1160)]);
        assert_eq!(next(1153, 0, 30), [now(1153, false), wait(1153, 1180)]);
        assert_eq!(next(1153, 0, 2), [now(1153, false), now(1153, true)]);
        // First message: no pin was active.
        let first = PwmRun::next(&at(1000, pwm(100, 100, 10, true)), None).expect("pin_n is set");
        assert_eq!(first.segs, [now(1000, true), now(1000, false)]);
        // Again inside the wait: back to 0 % and the end of `pin` at 1130 still counts.
        let zero =
            PwmRun::next(&at(1130, pwm(100, 0, 10, true)), Some(&half)).expect("pin_n is set");
        let again =
            PwmRun::next(&at(1134, pwm(100, 0, 10, true)), Some(&zero)).expect("pin_n is set");
        assert_eq!(again.segs, [now(1134, false), wait(1134, 1140)]);
        // Without `pin_n` there is nothing to wait for.
        let mut p = pwm(100, 100, 10, true);
        p.pin_n = None;
        assert_eq!(PwmRun::next(&p, Some(&half)), None);
    }

    // LoHuWiKa#158 C1, C2: another polarity does not wait; with the pins exchanged the dead
    // time counts from the other pin, also inside a wait.
    #[test]
    fn pwm_polarity_and_exchanged_pins() {
        let now = |t, level| vec![DriveSegment::level(t, level)];
        let next = |p, before: &PwmRun| PwmRun::next(&p, Some(before)).expect("pin_n is set");
        for active in [true, false] {
            // 0 % and 100 % of the other polarity are the same levels.
            let zero = PwmRun::next(&at(1000, pwm(100, 0, 10, active)), None).expect("pin_n");
            let got = next(at(1130, pwm(100, 100, 10, !active)), &zero);
            assert_eq!(got.segs, [now(1130, !active), now(1130, active)]);
        }
        // A is on from 10 to 50, B from 60 to 100. Then B is `pin`: 100 % turns it on.
        let half = PwmRun::next(&at(1000, pwm(100, 50, 10, true)), None).expect("pin_n");
        let wait = vec![
            DriveSegment::level(1130, false),
            DriveSegment::level(1140, true),
        ];
        let got = next(at(1130, pwm(100, 100, 10, true)), &half.swapped());
        assert_eq!(got.segs, [wait, now(1130, false)]);
        // Back inside that wait: A was on last, so it turns on at once.
        let back = next(at(1134, pwm(100, 100, 10, true)), &got.swapped());
        assert_eq!(back.segs, [now(1134, true), now(1134, false)]);
        assert_eq!(half.swapped().swapped(), half);
    }

    // LoHuWiKa#149 C3: three messages, every duty and dead time, at every ps: never both
    // active, and at least the dead time of the last message between the turn-off of one pin
    // and the turn-on of the other.
    #[test]
    fn pwm_changes_keep_the_dead_time() {
        const PERIOD: u64 = 6;
        let all: Vec<(u64, u64)> = (0..=PERIOD)
            .flat_map(|high| (0..=PERIOD / 2).map(move |dead| (high, dead)))
            .collect();
        for active in [true, false] {
            for &a in &all {
                for &b in &all {
                    // The second change comes at once, soon, or after a full period.
                    for &c in &[(0, b.1), (PERIOD, b.1), (3, b.1), (0, 3), (PERIOD, 3)] {
                        for t1 in 0..=2 * PERIOD {
                            for gap in [0, 1, 2, 3, PERIOD + 1] {
                                check_changes(PERIOD, active, [a, b, c], [0, t1, t1 + gap]);
                            }
                        }
                    }
                }
            }
        }
    }

    fn check_changes(period: u64, active: bool, msgs: [(u64, u64); 3], times: [u64; 3]) {
        let what = || format!("{msgs:?} {times:?} {active}");
        let mut run: Option<PwmRun> = None;
        // Last active pin and the end of its active time; pins active in the ps before.
        let mut last: [Option<u64>; 2] = [None; 2];
        for (k, &(high, dead)) in msgs.iter().enumerate() {
            let p = at(times[k], pwm(period, high, dead, active));
            let next = PwmRun::next(&p, run.as_ref()).expect("pin_n is set");
            let end = times.get(k + 1).copied().unwrap_or(times[k] + 3 * period);
            for t in times[k]..end {
                let on = [0, 1].map(|i| level_of(&next.segs[i], t) == Some(active));
                assert!(!(on[0] && on[1]), "both active at {t}: {}", what());
                for i in 0..2 {
                    if on[i] && last[i] != Some(t) {
                        let gap = last[1 - i].map_or(u64::MAX, |off| t - off);
                        assert!(gap >= dead, "pin {i} at {t}, gap {gap}: {}", what());
                    }
                }
                for i in 0..2 {
                    if on[i] {
                        last[i] = Some(t + 1);
                    }
                }
            }
            run = Some(next);
        }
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

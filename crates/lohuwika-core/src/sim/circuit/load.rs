// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Load drivers (LoHuWiKa#106): a current source whose value follows a schedule that grows
//! while the run goes on, for the supply current of a microcontroller.
//!
//! A segment is a constant current plus peaks. The value is continuous and piecewise
//! linear: a new segment is reached over the edge length of the driver, and every peak
//! starts and ends at 0. An ideal step into the inductance of a supply line would give an
//! endless voltage. All corners are breakpoints of the run, times are whole picoseconds.

use super::drive::ps_to_s;

/// Form of a [`LoadPeak`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeakShape {
    /// Up to the peak at half the width, then down.
    Triangle,
    /// Constant peak; rise and fall take 5 % of the width each.
    Pulse,
    /// This many triangles one after the other in the width.
    Burst(u32),
}

/// Extra current on top of a [`LoadSegment`], from its start on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LoadPeak {
    pub shape: PeakShape,
    /// Highest extra current in amperes.
    pub amps: f64,
    /// Length of one peak in ps.
    pub width_ps: u64,
    /// Time from start to start in ps; `None`: one peak only.
    pub period_ps: Option<u64>,
}

impl LoadPeak {
    /// Corners of one peak: number of them.
    fn corners(&self) -> u64 {
        match self.shape {
            PeakShape::Triangle => 3,
            PeakShape::Pulse => 4,
            PeakShape::Burst(n) => 2 * u64::from(n) + 1,
        }
    }

    /// Corner `i`: time in ps after the start of the peak, and share of `amps`.
    fn corner(&self, i: u64) -> (u64, f64) {
        let w = self.width_ps;
        let even = |parts: u64| {
            let t = u128::from(w) * u128::from(i) / u128::from(parts);
            (t as u64, f64::from(u8::from(i % 2 == 1)))
        };
        match self.shape {
            PeakShape::Triangle => even(2),
            PeakShape::Burst(n) => even(2 * u64::from(n)),
            PeakShape::Pulse => {
                let edge = (w / 20).max(1);
                match i {
                    0 => (0, 0.0),
                    1 => (edge, 1.0),
                    2 => (w - edge, 1.0),
                    _ => (w, 0.0),
                }
            }
        }
    }

    fn problem(&self) -> Option<&'static str> {
        if !self.amps.is_finite() {
            return Some("peak current must be finite");
        }
        let least = match self.shape {
            PeakShape::Burst(0) => return Some("a burst needs at least one peak"),
            _ => self.corners() - 1,
        };
        if self.width_ps < least {
            return Some("peak width is too short for its shape");
        }
        if self.period_ps.is_some_and(|p| p < self.width_ps) {
            return Some("peak period must not be shorter than its width");
        }
        None
    }

    /// Start in ps after the segment start of the last peak that begins at or before `dt`
    /// seconds.
    fn pass(&self, dt: f64) -> u64 {
        match self.period_ps {
            Some(p) => ((dt.max(0.0) * 1e12) as u64) / p * p,
            None => 0,
        }
    }

    /// First corner not before `x` ps of one peak, if any.
    fn corner_from(&self, x: f64) -> u64 {
        let (mut lo, mut hi) = (0, self.corners());
        while lo < hi {
            let mid = (lo + hi) / 2;
            if (self.corner(mid).0 as f64) < x {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        lo
    }

    /// Extra current `dt` seconds after the segment start.
    fn at(&self, dt: f64) -> f64 {
        let x = dt * 1e12 - self.pass(dt) as f64;
        let i = self.corner_from(x);
        if i == 0 || i == self.corners() {
            return 0.0;
        }
        let ((t0, y0), (t1, y1)) = (self.corner(i - 1), self.corner(i));
        self.amps * (y0 + (y1 - y0) * (x - t0 as f64) / (t1 - t0) as f64)
    }

    /// First corner after `after` (seconds) of the peaks of a segment that starts at
    /// `start` ps.
    fn next_corner(&self, start: u64, after: f64) -> f64 {
        let pass = self.pass(after - ps_to_s(start));
        // The pass can be one off after rounding: start one before, look at three.
        let period = self.period_ps.unwrap_or(0);
        let mut base = pass.saturating_sub(period);
        for _ in 0..3 {
            let time =
                |i: u64| ps_to_s(start.saturating_add(base).saturating_add(self.corner(i).0));
            let x = (after - ps_to_s(start)) * 1e12 - base as f64;
            let first = self.corner_from(x).saturating_sub(1);
            if let Some(t) = (first..self.corners()).map(time).find(|&t| t > after) {
                return t;
            }
            if period == 0 {
                break;
            }
            base += period;
        }
        f64::INFINITY
    }
}

/// Current of a load driver from `start_ps` on until the next segment.
#[derive(Debug, Clone, PartialEq)]
pub struct LoadSegment {
    /// Start in ps.
    pub start_ps: u64,
    /// Constant part in amperes.
    pub amps: f64,
    /// Peaks on top; they add up.
    pub peaks: Vec<LoadPeak>,
}

impl LoadSegment {
    /// Constant current `amps` from `start_ps` on.
    #[must_use]
    pub fn constant(start_ps: u64, amps: f64) -> Self {
        Self {
            start_ps,
            amps,
            peaks: Vec::new(),
        }
    }

    /// `Some(reason)` when the segment cannot be played.
    #[must_use]
    pub fn problem(&self) -> Option<&'static str> {
        if !self.amps.is_finite() {
            return Some("current must be finite");
        }
        self.peaks.iter().find_map(LoadPeak::problem)
    }

    /// Current in amperes at `t` seconds, at or after the start.
    #[must_use]
    pub fn at(&self, t: f64) -> f64 {
        let dt = t - ps_to_s(self.start_ps);
        self.amps + self.peaks.iter().map(|p| p.at(dt)).sum::<f64>()
    }
}

/// Schedule of one load driver.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct LoadSchedule {
    /// Length of the change to a new segment in seconds, above 0.
    edge: f64,
    /// Starts strictly rising, each with the current it starts from.
    segments: Vec<(f64, LoadSegment)>,
}

impl LoadSchedule {
    pub(crate) fn new(first: LoadSegment, edge: f64) -> Self {
        Self {
            edge,
            segments: vec![(first.amps, first)],
        }
    }

    /// Index of the segment that rules at `t`.
    fn ruling(&self, t: f64) -> usize {
        self.segments
            .partition_point(|(_, s)| ps_to_s(s.start_ps) < t)
            .saturating_sub(1)
    }

    /// Current in amperes at `t`.
    pub(crate) fn amps(&self, t: f64) -> f64 {
        let (from, s) = &self.segments[self.ruling(t)];
        let to = s.at(t);
        let x = (t - ps_to_s(s.start_ps)) / self.edge;
        if x >= 1.0 {
            to
        } else {
            from + (to - from) * x.max(0.0)
        }
    }

    /// Next corner after `after`, infinity if none.
    pub(crate) fn next_break(&self, after: f64) -> f64 {
        let k = self.ruling(after);
        let s = &self.segments[k].1;
        let start = ps_to_s(s.start_ps);
        let peaks = s.peaks.iter().map(|p| p.next_corner(s.start_ps, after));
        let next = self.segments.get(k + 1).map(|(_, n)| ps_to_s(n.start_ps));
        peaks
            .chain(next)
            .chain([start, start + self.edge])
            .filter(|&t| t > after)
            .fold(f64::INFINITY, f64::min)
    }

    /// Add `seg` (already checked): it replaces every segment that starts at or after its
    /// start. Segments that ended before `now` (seconds) are dropped.
    pub(crate) fn push(&mut self, seg: LoadSegment, now: f64) {
        let from = self.amps(ps_to_s(seg.start_ps));
        let keep = self
            .segments
            .partition_point(|(_, s)| s.start_ps < seg.start_ps);
        self.segments.truncate(keep);
        if keep > 0 {
            self.segments.drain(..self.ruling(now));
        }
        self.segments.push((from, seg));
    }

    /// Bytes on the heap (snapshot size).
    pub(crate) fn heap_bytes(&self) -> usize {
        std::mem::size_of_val(self.segments.as_slice())
            + self
                .segments
                .iter()
                .map(|(_, s)| std::mem::size_of_val(s.peaks.as_slice()))
                .sum::<usize>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peak(shape: PeakShape, width_ps: u64, period_ps: Option<u64>) -> LoadPeak {
        LoadPeak {
            shape,
            amps: 2.0,
            width_ps,
            period_ps,
        }
    }

    fn schedule(peaks: Vec<LoadPeak>) -> LoadSchedule {
        let first = LoadSegment {
            start_ps: 0,
            amps: 1.0,
            peaks,
        };
        LoadSchedule::new(first, 1e-12)
    }

    fn near(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-6, "{a} {b}");
    }

    fn breaks(s: &LoadSchedule, n: usize) -> Vec<u64> {
        let mut t = 1e-12;
        (0..n)
            .map(|_| {
                t = s.next_break(t);
                (t * 1e12).round() as u64
            })
            .collect()
    }

    #[test]
    fn triangle_and_pulse_repeat() {
        let s = schedule(vec![peak(PeakShape::Triangle, 1000, Some(5000))]);
        for pass in [0, 5000, 5_000_000_000] {
            for (x, want) in [(250, 2.0), (500, 3.0), (750, 2.0), (1000, 1.0), (3000, 1.0)] {
                near(s.amps(ps_to_s(pass + x)), want);
            }
        }
        assert_eq!(breaks(&s, 5), [500, 1000, 5000, 5500, 6000]);
        let s = schedule(vec![peak(PeakShape::Pulse, 1000, Some(5000))]);
        for (x, want) in [(25, 2.0), (50, 3.0), (950, 3.0), (975, 2.0), (1001, 1.0)] {
            near(s.amps(ps_to_s(x)), want);
        }
        assert_eq!(breaks(&s, 5), [50, 950, 1000, 5000, 5050]);
    }

    #[test]
    fn burst_once_and_sum_of_peaks() {
        let burst = peak(PeakShape::Burst(2), 1000, None);
        let s = schedule(vec![burst, peak(PeakShape::Triangle, 1000, None)]);
        near(s.amps(ps_to_s(250)), 4.0);
        near(s.amps(ps_to_s(500)), 3.0);
        near(s.amps(ps_to_s(750)), 4.0);
        near(s.amps(ps_to_s(1500)), 1.0);
        assert_eq!(breaks(&s, 4), [250, 500, 750, 1000]);
        assert!(s.next_break(ps_to_s(1000)).is_infinite());
    }

    #[test]
    fn new_segment_is_reached_over_the_edge() {
        let mut s = LoadSchedule::new(LoadSegment::constant(0, 1.0), 100e-12);
        s.push(LoadSegment::constant(1000, 3.0), 0.0);
        near(s.amps(ps_to_s(1000)), 1.0);
        near(s.amps(ps_to_s(1050)), 2.0);
        near(s.amps(ps_to_s(1100)), 3.0);
        // Inside the edge: goes on from the value there. A later start is replaced.
        s.push(LoadSegment::constant(5000, 9.0), 0.0);
        s.push(LoadSegment::constant(1050, 0.0), 0.0);
        near(s.amps(ps_to_s(1050)), 2.0);
        near(s.amps(ps_to_s(1100)), 1.0);
        near(s.amps(ps_to_s(9000)), 0.0);
        s.push(LoadSegment::constant(3000, 1.0), ps_to_s(2000));
        assert_eq!(s.segments.len(), 2);
        near(s.amps(ps_to_s(2000)), 0.0);
        // Same start: the later one wins.
        s.push(LoadSegment::constant(3000, 5.0), ps_to_s(2000));
        near(s.amps(ps_to_s(4000)), 5.0);
    }

    #[test]
    fn problems_are_found() {
        let bad = |p: LoadPeak| p.problem();
        assert_eq!(bad(peak(PeakShape::Triangle, 2, Some(2))), None);
        assert!(bad(peak(PeakShape::Triangle, 1, None)).is_some());
        assert!(bad(peak(PeakShape::Pulse, 2, None)).is_some());
        assert!(bad(peak(PeakShape::Burst(0), 100, None)).is_some());
        assert!(bad(peak(PeakShape::Pulse, 100, Some(99))).is_some());
        assert!(LoadSegment::constant(0, f64::NAN).problem().is_some());
    }
}

// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Load drivers (LoHuWiKa#106) in a run.
#![allow(clippy::unwrap_used)]

use lohuwika_core::sim::circuit::{
    Circuit, DriveSegment, LoadPeak, LoadSegment, PeakShape, PinDrive, Settings, SimResult,
    Transient, Waveform,
};

/// 3 V behind 1 Ohm to `vdd`, `cap` at `vdd`, load from `vdd` to ground.
fn supply(amps: f64, cap: Option<f64>) -> (Circuit, usize) {
    let mut c = Circuit::new();
    let v = Waveform {
        low: 3.0,
        high: 3.0,
        ..Waveform::default()
    };
    c.voltage("in", "0", v, "").unwrap();
    c.resistor("in", "vdd", 1.0).unwrap();
    if let Some(farad) = cap {
        c.capacitor("vdd", "0", farad).unwrap();
    }
    let k = c
        .load_driver("vdd", "0", LoadSegment::constant(0, amps), 10e-9)
        .unwrap();
    (c, k)
}

fn settings() -> Settings {
    Settings {
        stop: 100e-6,
        max_step: 1e-6,
        ..Settings::default()
    }
}

fn vdd(r: &SimResult) -> Vec<(f64, f64)> {
    let k = r.nodes.iter().position(|n| n == "vdd").unwrap();
    r.samples.iter().map(|s| (s.time, s.volts[k])).collect()
}

fn pulses() -> LoadSegment {
    LoadSegment {
        start_ps: 20_000_000,
        amps: 0.1,
        peaks: vec![LoadPeak {
            shape: PeakShape::Pulse,
            amps: 2.0,
            width_ps: 50_000,
            period_ps: Some(10_000_000),
        }],
    }
}

// Peaks of 50 ns are hit with steps of 1 us; charge over the run is exact.
#[test]
fn short_peaks_are_not_missed() {
    let (c, k) = supply(0.5, None);
    let s = settings();
    let mut t = Transient::new();
    t.start(&c, &s).unwrap();
    t.load(k, pulses()).unwrap();
    t.advance_to(100e-6).unwrap();
    let mut v = vdd(t.result().unwrap());
    // Sample 0 is the zero state before the first solution.
    assert!((v[1].1 - 2.5).abs() < 1e-9);
    v[0].1 = v[1].1;
    let low = v.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
    assert!((low - 0.9).abs() < 1e-6, "{low}");
    let charge: f64 = v
        .windows(2)
        .map(|w| (w[1].0 - w[0].0) * (6.0 - w[0].1 - w[1].1) / 2.0)
        .sum();
    // 0.5 A for 20 us and half of the change in 10 ns, then 0.1 A and 8 peaks of 95 nC.
    let want = 10e-6 + 0.4 * 5e-9 + 8e-6 + 8.0 * 95e-9;
    // The first peak starts inside the change: less than its rise is missing.
    assert!((charge - want).abs() < 2.0 * 10e-9, "{charge} {want}");
}

// A snapshot takes the schedule back: same samples as without the second segment.
#[test]
fn restore_takes_a_segment_back() {
    let (c, k) = supply(0.5, Some(1e-6));
    let s = settings();
    let run = |detour: bool| {
        let mut t = Transient::new();
        t.start(&c, &s).unwrap();
        t.load(k, pulses()).unwrap();
        t.advance_to(50e-6).unwrap();
        let saved = t.snapshot().unwrap();
        if detour {
            t.load(k, LoadSegment::constant(51_000_000, 1.5)).unwrap();
            t.advance_to(70e-6).unwrap();
            assert!(vdd(t.result().unwrap()).last().unwrap().1 < 1.6);
            t.restore(&saved).unwrap();
        }
        t.advance_to(100e-6).unwrap();
        t.into_result().unwrap().samples
    };
    assert_eq!(run(true), run(false));
}

#[test]
fn errors() {
    let (mut c, k) = supply(0.1, None);
    for (start, amps, edge) in [(0, f64::NAN, 1e-9), (1, 0.1, 1e-9), (0, 0.1, 0.0)] {
        let first = LoadSegment::constant(start, amps);
        assert!(c.load_driver("vdd", "0", first, edge).is_err());
    }
    let drive = PinDrive {
        low: 0.0,
        high: 1.0,
        ohms: 1.0,
        edge: 0.0,
    };
    let pin = c.pin_driver("p", drive, false).unwrap();
    let s = settings();
    let mut t = Transient::new();
    let text = |r: lohuwika_core::Result<()>| r.unwrap_err().message().to_owned();
    let seg = |t| LoadSegment::constant(t, 0.2);
    assert_eq!(text(t.load(k, seg(0))), "E0352: load called before start");
    t.start(&c, &s).unwrap();
    let unknown = "E0355: load: unknown load driver 1, the circuit has 2 drivers";
    assert_eq!(text(t.load(pin, seg(0))), unknown);
    assert!(text(t.drive(k, DriveSegment::level(0, true))).starts_with("E0355: drive: "));
    let nan = text(t.load(k, LoadSegment::constant(0, f64::NAN)));
    assert_eq!(nan, "E0357: load: current must be finite");
    t.advance_to(1e-6).unwrap();
    assert!(text(t.load(k, seg(5))).starts_with("E0356: load: start "));
}

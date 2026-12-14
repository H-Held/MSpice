// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! LoHuWiKa#057 engine hooks: pin drivers (`Circuit::pin_driver`, `Transient::drive`) and
//! `Transient::advance_past`. Codes E0355 to E0357.
#![allow(clippy::unwrap_used)]

use std::fs;

use lohuwika_core::sim::circuit::{
    ps_to_s, Circuit, DriveSegment, PinDrive, Sample, Settings, Transient, Waveform,
};

const PIN: PinDrive = PinDrive {
    low: 0.0,
    high: 3.3,
    ohms: 25.0,
    edge: 0.0,
};

/// Driver into an RC plus a diode to ground (nonlinear).
fn led_rc() -> (Circuit, usize) {
    let mut c = Circuit::new();
    let pin = c.pin_driver("pin", PIN, false).unwrap();
    c.resistor("pin", "a", 330.0).unwrap();
    c.capacitor("a", "0", 100e-9).unwrap();
    c.diode("a", "0", 1e-14, 0.05).unwrap();
    (c, pin)
}

fn settings() -> Settings {
    Settings {
        stop: 5e-3,
        max_step: 20e-6,
        ..Settings::default()
    }
}

fn settings_for(stop: f64, max_step: f64) -> Settings {
    Settings {
        stop,
        max_step,
        ..Settings::default()
    }
}

fn bits(samples: &[Sample]) -> Vec<(u64, Vec<u64>)> {
    samples
        .iter()
        .map(|s| {
            (
                s.time.to_bits(),
                s.volts.iter().map(|v| v.to_bits()).collect(),
            )
        })
        .collect()
}

/// The co-simulation loop in small: windows of `window` s run with `advance_past`; an event
/// inside a window rolls back to the window start, lands on the event and sets the segment
/// (as `lohuwika-cosim` does after an early stop).
fn windows(
    c: &Circuit,
    cfg: &Settings,
    pin: usize,
    events: &[DriveSegment],
    window: f64,
) -> Vec<Sample> {
    let mut t = Transient::new();
    t.start(c, cfg).unwrap();
    let mut next = 0;
    loop {
        let now = t.time().unwrap();
        if now >= cfg.stop {
            break;
        }
        let saved = t.snapshot().unwrap();
        let reached = t.advance_past((now + window).min(cfg.stop)).unwrap();
        let until_ps = (reached * 1e12).ceil() as u64;
        if let Some(e) = events.get(next).filter(|e| e.start_ps <= until_ps) {
            let te = ps_to_s(e.start_ps);
            if te < reached {
                t.restore(&saved).unwrap();
            }
            t.advance_to(te).unwrap();
            t.drive(pin, e.clone()).unwrap();
            next += 1;
        }
    }
    t.into_result().unwrap().samples
}

// C4 of eval.md at engine level: one PWM segment gives the same samples, bit for bit, as
// its edges set one by one.
#[test]
fn pwm_equals_single_edges_bit_for_bit() {
    let (c, pin) = led_rc();
    let cfg = settings();
    let ms = 1_000_000_000_u64;
    let pwm = DriveSegment::pattern(ms, vec![(true, ms / 4), (false, 3 * ms / 4)], true, false);
    let mut edges = Vec::new();
    for k in 0..4 {
        edges.push(DriveSegment::level(ms + k * ms, true));
        edges.push(DriveSegment::level(ms + k * ms + ms / 4, false));
    }
    let a = windows(&c, &cfg, pin, &[pwm], 37e-6);
    let b = windows(&c, &cfg, pin, &edges, 37e-6);
    assert_eq!(bits(&a), bits(&b));
    // The pin really switches: high plateau after 1 ms + 0.2 ms, low again at 1.9 ms.
    let at = |s: &[Sample], t: f64| s.iter().find(|x| x.time >= t).unwrap().volts[1];
    assert!(at(&a, 1.2e-3) > 1.0, "{}", at(&a, 1.2e-3));
    assert!(at(&a, 1.9e-3) < 0.3, "{}", at(&a, 1.9e-3));
    // Negative: one edge moved by 1 ns changes the samples.
    let mut moved = edges.clone();
    moved[3].start_ps += 1000;
    let m = windows(&c, &cfg, pin, &moved, 37e-6);
    assert_ne!(bits(&a), bits(&m));
}

// Edges land exactly: the sample at the edge time has the old level (left-continuous), the
// next one moves towards the new level.
#[test]
fn edge_is_a_breakpoint_and_left_continuous() {
    let mut c = Circuit::new();
    let pin = c.pin_driver("p", PIN, false).unwrap();
    c.resistor("p", "0", 25.0).unwrap();
    let cfg = Settings {
        stop: 1e-3,
        max_step: 30e-6,
        ..Settings::default()
    };
    let mut t = Transient::new();
    t.start(&c, &cfg).unwrap();
    t.drive(pin, DriveSegment::level(500_000_000, true))
        .unwrap();
    t.advance_to(1e-3).unwrap();
    let s = &t.result().unwrap().samples;
    let k = s
        .iter()
        .position(|x| x.time == 5e-4)
        .expect("lands on 0.5 ms");
    assert_eq!(s[k].volts[1], 0.0);
    assert!(
        (s[k + 1].volts[1] - 1.65).abs() < 1e-12,
        "{}",
        s[k + 1].volts[1]
    );
    assert!((s.last().unwrap().volts[1] - 1.65).abs() < 1e-12);
}

// Restore also restores the schedule: a segment set after the snapshot is gone.
#[test]
fn restore_restores_the_schedule() {
    let (c, pin) = led_rc();
    let cfg = settings();
    let mut plain = Transient::new();
    plain.start(&c, &cfg).unwrap();
    plain.advance_to(2e-3).unwrap();
    let mut t = Transient::new();
    t.start(&c, &cfg).unwrap();
    t.advance_to(1e-3).unwrap();
    let saved = t.snapshot().unwrap();
    t.drive(pin, DriveSegment::level(1_500_000_000, true))
        .unwrap();
    t.advance_to(2e-3).unwrap();
    assert_ne!(t.result().unwrap().samples, plain.result().unwrap().samples);
    t.restore(&saved).unwrap();
    t.advance_to(2e-3).unwrap();
    // Same samples as a run without the segment, except the piece end at 1 ms.
    let mut pieces = Transient::new();
    pieces.start(&c, &cfg).unwrap();
    pieces.advance_to(1e-3).unwrap();
    pieces.advance_to(2e-3).unwrap();
    assert_eq!(
        bits(&t.result().unwrap().samples),
        bits(&pieces.result().unwrap().samples)
    );
}

// advance_past: no breakpoint at the target; whole run equals pieces; limits.
#[test]
fn advance_past_runs_without_breakpoints() {
    let (c, _) = led_rc();
    let cfg = settings();
    let whole = c.run(&cfg).unwrap();
    let mut t = Transient::new();
    t.start(&c, &cfg).unwrap();
    let mut target = 0.0;
    while target < cfg.stop {
        target = (target + 13.7e-6).min(cfg.stop);
        let reached = t.advance_past(target).unwrap();
        assert!(reached >= target - 1e-14);
        assert_eq!(t.time(), Some(reached));
    }
    assert_eq!(bits(&t.result().unwrap().samples), bits(&whole.samples));
    // Target at or before the current time: nothing happens.
    let n = t.result().unwrap().samples.len();
    assert_eq!(t.advance_past(1e-3).unwrap(), t.time().unwrap());
    assert_eq!(t.result().unwrap().samples.len(), n);
}

#[test]
fn advance_past_errors() {
    let (c, _) = led_rc();
    let cfg = settings();
    let mut t = Transient::new();
    assert_eq!(
        t.advance_past(1e-3).unwrap_err().message(),
        "E0352: advance_past called before start"
    );
    t.start(&c, &cfg).unwrap();
    assert_eq!(
        t.advance_past(6e-3).unwrap_err().message(),
        "E0354: advance_past: time 0.006 is after stop time 0.005"
    );
    assert_eq!(
        t.advance_past(f64::NAN).unwrap_err().message(),
        "E0354: advance_past: time must be a number, got NaN"
    );
    assert_eq!(t.result().unwrap().samples.len(), 1, "nothing ran");
}

// E0353 through advance_past: a B source turning NaN.
#[test]
fn advance_past_reports_a_failed_step() {
    let mut c = Circuit::new();
    c.voltage(
        "in",
        "0",
        Waveform {
            high: 1.0,
            ..Waveform::default()
        },
        "",
    )
    .unwrap();
    c.resistor("in", "out", 1e3).unwrap();
    c.capacitor("out", "0", 1e-6).unwrap();
    c.behavioural_current(
        "out",
        "0",
        &["out", lohuwika_core::sim::circuit::TIME_CONTROL],
        Box::new(|v: &[f64]| if v[1] > 5e-4 { f64::NAN } else { v[0] * 1e-4 }),
        "",
    )
    .unwrap();
    let cfg = Settings {
        stop: 1e-3,
        max_step: 1e-5,
        ..Settings::default()
    };
    let mut t = Transient::new();
    t.start(&c, &cfg).unwrap();
    let e = t.advance_past(1e-3).unwrap_err();
    assert!(
        e.message()
            .starts_with("E0353: advance_past: simulation failed at t="),
        "{}",
        e.message()
    );
}

#[test]
fn drive_errors_leave_the_schedule_unchanged() {
    let (c, pin) = led_rc();
    let cfg = settings();
    let mut t = Transient::new();
    assert_eq!(
        t.drive(pin, DriveSegment::level(0, true))
            .unwrap_err()
            .message(),
        "E0352: drive called before start"
    );
    t.start(&c, &cfg).unwrap();
    t.advance_to(1e-3).unwrap();
    assert_eq!(
        t.drive(1, DriveSegment::level(2_000_000_000, true))
            .unwrap_err()
            .message(),
        "E0355: drive: unknown pin driver 1, the circuit has 1"
    );
    assert_eq!(
        t.drive(pin, DriveSegment::level(999_999_999, true))
            .unwrap_err()
            .message(),
        "E0356: drive: start 0.000999999999 is before current time 0.001"
    );
    assert_eq!(
        t.drive(
            pin,
            DriveSegment::pattern(2_000_000_000, vec![(true, 0)], false, false)
        )
        .unwrap_err()
        .message(),
        "E0357: drive: item duration must be at least 1 ps"
    );
    assert_eq!(
        t.drive(
            pin,
            DriveSegment::pattern(2_000_000_000, vec![], true, false)
        )
        .unwrap_err()
        .message(),
        "E0357: drive: repeat needs at least one item"
    );
    // Nothing was set: same samples as without any drive.
    t.advance_to(3e-3).unwrap();
    let mut plain = Transient::new();
    plain.start(&c, &cfg).unwrap();
    plain.advance_to(1e-3).unwrap();
    plain.advance_to(3e-3).unwrap();
    assert_eq!(
        bits(&t.result().unwrap().samples),
        bits(&plain.result().unwrap().samples)
    );
}

#[test]
fn pin_driver_checks_its_values() {
    let mut c = Circuit::new();
    for bad in [
        PinDrive { ohms: 0.0, ..PIN },
        PinDrive {
            ohms: f64::INFINITY,
            ..PIN
        },
        PinDrive {
            high: f64::NAN,
            ..PIN
        },
        PinDrive {
            low: f64::INFINITY,
            ..PIN
        },
    ] {
        assert_eq!(
            c.pin_driver("p", bad, false).unwrap_err().message(),
            "pin driver needs finite levels and a positive finite resistance"
        );
    }
    for edge in [-1e-9, f64::NAN, f64::INFINITY] {
        assert_eq!(
            c.pin_driver("p", PinDrive { edge, ..PIN }, false)
                .unwrap_err()
                .message(),
            "pin driver needs a finite edge length of at least 0"
        );
    }
    assert_eq!(c.pin_drivers(), 0);
    assert_eq!(c.node_names().len(), 1, "no net registered");
    // Start level high: the operating point already sees it.
    let p = c.pin_driver("p", PIN, true).unwrap();
    assert_eq!(p, 0);
    let r = c
        .run(&Settings {
            stop: 1e-6,
            max_step: 1e-7,
            operating_point: true,
            ..Settings::default()
        })
        .unwrap();
    // 1e-9: GMIN to ground in the operating point.
    assert!(
        (r.samples[0].volts[1] - 3.3).abs() < 1e-9,
        "{}",
        r.samples[0].volts[1]
    );
}

/// Codes `E035n` in `src/sim/circuit/stepwise/pins.rs`.
fn codes() -> Vec<String> {
    let src = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/sim/circuit/stepwise/pins.rs"
    ))
    .unwrap();
    let mut v: Vec<String> = src
        .match_indices("E035")
        .filter_map(|(p, _)| src.get(p..p + 5))
        .filter(|c| c[1..].chars().all(|d| d.is_ascii_digit()))
        .map(str::to_owned)
        .collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn every_code_has_an_explain_text() {
    let doc = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/api/transient.md"
    ))
    .unwrap();
    let c = codes();
    assert_eq!(c, ["E0352", "E0353", "E0354", "E0355", "E0356", "E0357"]);
    let missing = |d: &str| -> Vec<String> {
        c.iter()
            .filter(|k| !d.contains(&format!("| {k} |")))
            .cloned()
            .collect()
    };
    assert_eq!(missing(&doc), Vec::<String>::new());
    let cut = doc.replace("| E0356 |", "| E0356x |");
    assert_eq!(missing(&cut), ["E0356"]);
}

/// Driver with edge length `edge` into 1 kOhm; the level goes high at 1 us.
fn ramp_run(edge: f64, segment: DriveSegment) -> Vec<Sample> {
    let mut c = Circuit::new();
    let pin = c.pin_driver("p", PinDrive { edge, ..PIN }, false).unwrap();
    c.resistor("p", "0", 1000.0).unwrap();
    let cfg = settings_for(10e-6, 0.4e-6);
    let mut tr = Transient::new();
    tr.start(&c, &cfg).unwrap();
    tr.drive(pin, segment).unwrap();
    tr.advance_to(10e-6).unwrap();
    tr.into_result().unwrap().samples
}

fn v_at(samples: &[Sample], t: f64) -> f64 {
    let s = samples
        .iter()
        .find(|s| (s.time - t).abs() < 1e-15)
        .unwrap_or_else(|| panic!("no sample at {t}"));
    s.volts[1]
}

#[test]
fn edge_length_ramps_the_level() {
    let high = 3.3 * 1000.0 / 1025.0;
    let s = ramp_run(1e-6, DriveSegment::level(1_000_000, true));
    // Boundary and ramp end are breakpoints; linear in between.
    assert!(v_at(&s, 1e-6).abs() < 1e-12);
    assert!((v_at(&s, 2e-6) - high).abs() < 1e-9);
    let mid = s
        .iter()
        .find(|x| x.time > 1.2e-6 && x.time < 1.8e-6)
        .unwrap();
    let want = high * (mid.time - 1e-6) / 1e-6;
    assert!(
        (mid.volts[1] - want).abs() < 1e-9,
        "{} vs {want}",
        mid.volts[1]
    );
    // Negative: edge 0 is a step, high right after the boundary.
    let s = ramp_run(0.0, DriveSegment::level(1_000_000, true));
    let after = s.iter().find(|x| x.time > 1e-6).unwrap();
    assert!((after.volts[1] - high).abs() < 1e-9);
}

#[test]
fn ramp_is_cut_at_the_next_boundary() {
    // High for 0.5 us only, edge 1 us: up for 0.5 us, then down over 1 us.
    let pulse = DriveSegment::pattern(1_000_000, vec![(true, 500_000)], false, false);
    let s = ramp_run(1e-6, pulse);
    let high = 3.3 * 1000.0 / 1025.0;
    assert!((v_at(&s, 1.5e-6) - high).abs() < 1e-9);
    assert!(v_at(&s, 2.5e-6).abs() < 1e-9);
    assert!(s.iter().all(|x| x.volts[1] <= high + 1e-9));
}

#[test]
fn ramp_into_a_led_runs() {
    let run = |edge: f64| {
        let mut c = Circuit::new();
        let pin = c.pin_driver("p", PinDrive { edge, ..PIN }, false).unwrap();
        c.resistor("p", "a", 330.0).unwrap();
        c.diode("a", "0", 1e-20, 1.8 * 0.025_852).unwrap();
        let cfg = settings_for(3e-3, 1e-6);
        let mut tr = Transient::new();
        tr.start(&c, &cfg).unwrap();
        tr.drive(pin, DriveSegment::level(1_000_000_000, true))
            .unwrap();
        tr.advance_to(3e-3).map(|_| ())
    };
    run(1e-9).unwrap();
    run(1e-6).unwrap();
}

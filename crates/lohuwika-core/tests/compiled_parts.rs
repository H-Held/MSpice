// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Parts of LoHuWiKa#163 on the compiled solver: no fallback, every node and probed current
//! within the limit of R3, `10 * (reltol * max |v| + abstol)`, of the general solver. The
//! steps may differ in the last digits: the general solution is interpolated linearly
//! between its points.
#![allow(clippy::unwrap_used)]

use lohuwika_core::magnetics::InductorCurve;
use lohuwika_core::sim::circuit::{Circuit, LedCurve, LteMethod, Settings, SimResult, Waveform};

/// The settings of `lohuwika run`.
fn settings(compiled: bool, stop: f64, max_step: f64) -> Settings {
    Settings {
        stop,
        max_step,
        adaptive: true,
        lte_method: LteMethod::Predictor,
        newton_max: 10,
        newton_cut: 8.0,
        predict_guess: true,
        compiled,
        ..Settings::default()
    }
}

/// Largest error of `got` against `want` per column (nodes, then currents) as a share of the
/// limit.
fn worst(got: &SimResult, want: &SimResult, s: &Settings) -> f64 {
    let columns = |r: &SimResult, i: usize| -> Vec<f64> {
        let x = &r.samples[i];
        x.volts[1..].iter().chain(&x.amps).copied().collect()
    };
    let n = want.nodes.len() - 1 + want.currents.len();
    let mut top = vec![0.0_f64; n];
    for i in 0..want.samples.len() {
        for (t, v) in top.iter_mut().zip(columns(want, i)) {
            *t = t.max(v.abs());
        }
    }
    let mut worst = 0.0_f64;
    for (k, a) in got.samples.iter().enumerate() {
        let i = want.samples.partition_point(|b| b.time < a.time);
        let b = i.min(want.samples.len() - 1);
        let wb = columns(want, b);
        let want_now: Vec<f64> = if i == 0 || want.samples[b].time == a.time {
            wb
        } else {
            let (p, q) = (&want.samples[i - 1], &want.samples[b]);
            let f = (a.time - p.time) / (q.time - p.time);
            let wp = columns(want, i - 1);
            wp.iter().zip(&wb).map(|(p, q)| p + f * (q - p)).collect()
        };
        for ((g, w), t) in columns(got, k).iter().zip(want_now).zip(&top) {
            let limit = 10.0 * (s.rel_tol * t + s.abs_tol);
            worst = worst.max((g - w).abs() / limit);
        }
    }
    worst
}

/// Fitted LED strands (`led_strand`) behind resistors, switched by a PWM source; each
/// strand reports its current.
fn led_strands(count: usize) -> Circuit {
    let mut c = Circuit::new();
    let pwm = Waveform {
        low: 0.0,
        high: 24.0,
        rise: 1e-6,
        fall: 1e-6,
        on: 4e-5,
        period: 1e-4,
        ..Waveform::default()
    };
    c.voltage("vin", "0", pwm, "").unwrap();
    for i in 0..count {
        let curve = LedCurve {
            k: 15.0 + i as f64,
            u0: 18.0,
            s: 0.25,
            p: 1.1,
            ..LedCurve::default()
        };
        let a = format!("a{i}");
        c.resistor("vin", &a, 100.0).unwrap();
        c.capacitor(&a, "0", 1e-8).unwrap();
        c.led_strand(&a, "0", &curve, &format!("led{i}")).unwrap();
    }
    c
}

#[test]
fn led_strands_run_compiled_within_the_limit() {
    let c = led_strands(3);
    let s = settings(true, 3e-4, 1e-6);
    let table = c.run_table(&s).unwrap();
    assert_eq!(table.fallback, None);
    let compiled = table.into_samples();
    assert_eq!(compiled.currents.len(), 3);
    let general = c.run(&settings(false, 3e-4, 1e-6)).unwrap();
    assert_eq!(compiled.currents, general.currents);
    // The strands conduct: about 50 mA at the end of the on time.
    let on = general
        .samples
        .iter()
        .map(|x| x.amps[0])
        .fold(0.0, f64::max);
    assert!(on > 1e-2, "{on}");
    let share = worst(&compiled, &general, &s);
    assert!(share <= 1.0, "error {share} of the limit");
}

/// Saturating inductor: 5 V pulses through 1 Ohm; the current passes the last table point
/// (2 A), which gives one notice.
fn saturating() -> Circuit {
    let mut c = Circuit::new();
    let pulse = Waveform {
        low: 0.0,
        high: 5.0,
        rise: 1e-7,
        fall: 1e-7,
        on: 2e-5,
        period: 4e-5,
        ..Waveform::default()
    };
    c.voltage("in", "0", pulse, "").unwrap();
    c.resistor("in", "a", 1.0).unwrap();
    let points = [(0.0, 10e-6), (0.5, 9e-6), (1.0, 6e-6), (2.0, 2e-6)];
    let curve = InductorCurve::new("L1", &points).unwrap();
    c.saturable_inductor("a", "0", curve, "L1").unwrap();
    c
}

#[test]
fn saturating_inductor_runs_compiled_within_the_limit() {
    let c = saturating();
    let s = settings(true, 1.2e-4, 1e-7);
    let table = c.run_table(&s).unwrap();
    assert_eq!(table.fallback, None);
    let compiled = table.into_samples();
    let general = c.run(&settings(false, 1.2e-4, 1e-7)).unwrap();
    let top = general
        .samples
        .iter()
        .map(|x| x.amps[0])
        .fold(0.0, f64::max);
    assert!(top > 2.5, "{top}");
    assert_eq!(compiled.notices, general.notices);
    assert_eq!(compiled.notices.len(), 1);
    let share = worst(&compiled, &general, &s);
    assert!(share <= 1.0, "error {share} of the limit");
}

#[test]
fn backward_euler_runs_compiled_within_the_limit() {
    // The LED strands and the saturating inductor with `method=euler`: every step doubles.
    for c in [led_strands(3), saturating()] {
        let euler = |compiled| Settings {
            method: lohuwika_core::sim::circuit::Method::BackwardEuler,
            ..settings(compiled, 1.2e-4, 1e-6)
        };
        let table = c.run_table(&euler(true)).unwrap();
        assert_eq!(table.fallback, None);
        let compiled = table.into_samples();
        let general = c.run(&euler(false)).unwrap();
        let share = worst(&compiled, &general, &euler(true));
        assert!(share <= 1.0, "error {share} of the limit");
    }
}

#[test]
fn breakpoints_run_compiled_within_the_limit() {
    // A current that starts at a breakpoint: the compiled solver lands on it as the general one.
    let t0 = 0.4567e-3;
    let mut c = Circuit::new();
    c.behavioural_current(
        "0",
        "a",
        &[lohuwika_core::sim::circuit::TIME_CONTROL],
        Box::new(move |v: &[f64]| if v[0] > t0 { 1e-3 } else { 0.0 }),
        "",
    )
    .unwrap();
    c.resistor("a", "0", 1e3).unwrap();
    c.capacitor("a", "0", 1e-6).unwrap();
    c.breakpoint(t0).unwrap();
    c.breakpoint(2.5e-3).unwrap();
    let table = c.run_table(&settings(true, 3e-3, 1e-5)).unwrap();
    assert_eq!(table.fallback, None);
    let compiled = table.into_samples();
    let general = c.run(&settings(false, 3e-3, 1e-5)).unwrap();
    for bp in [t0, 2.5e-3] {
        assert!(
            compiled.samples.iter().any(|s| s.time == bp),
            "lands on {bp}"
        );
    }
    assert_eq!(compiled.rejected, general.rejected);
    let share = worst(&compiled, &general, &settings(true, 3e-3, 1e-5));
    assert!(share <= 1.0, "error {share} of the limit");
}

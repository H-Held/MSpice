// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! LoHuWiKa#061: `Circuit::operating_point` equals the start point of the transient (R4, eval
//! C4 and C10) on five circuits of the golden cases (`tests/golden.rs`), with
//! `operating_point` switched on.

#![allow(clippy::unwrap_used)]

use lohuwika_core::sim::circuit::{
    Circuit, DiodeParams, OpOutcome, OperatingPoint, Sample, Settings, WavePoint, Waveform,
};
use lohuwika_core::sim::linear_solver::LinearBackend;

fn dc(v: f64) -> Waveform {
    Waveform {
        high: v,
        ..Waveform::default()
    }
}

fn settings(stop: f64, max_step: f64, adaptive: bool) -> Settings {
    Settings {
        stop,
        max_step,
        adaptive,
        operating_point: true,
        linear_backend: LinearBackend::Dense,
        ..Settings::default()
    }
}

/// `models_operating_point`: diode, RL, RC branches.
fn models_operating_point() -> (Circuit, Settings) {
    let mut c = Circuit::new();
    let trace = Waveform {
        trace: vec![
            WavePoint {
                time: 0.0,
                volts: 5.0,
            },
            WavePoint {
                time: 1e-3,
                volts: 5.0,
            },
        ],
        ..Waveform::default()
    };
    c.voltage("vs", "0", trace, "i(vs)").unwrap();
    c.resistor("vs", "a", 1e3).unwrap();
    c.diode("a", "0", 1e-14, 0.02585).unwrap();
    c.capacitor("a", "0", 1e-6).unwrap();
    c.resistor("vs", "l", 10.0).unwrap();
    c.inductor("l", "m", 1e-3, "").unwrap();
    c.resistor("m", "0", 10.0).unwrap();
    c.capacitor("vs", "f", 1e-9).unwrap();
    c.resistor("f", "g", 1e3).unwrap();
    c.capacitor("g", "0", 1e-9).unwrap();
    (c, settings(1e-4, 1e-6, true))
}

/// `sf_tt_recovery`: diode with transit time behind 1 kOhm, source at 10 V at t = 0.
fn sf_tt_recovery() -> (Circuit, Settings) {
    let mut c = Circuit::new();
    let pulse = Waveform {
        pulse: true,
        low: 10.0,
        high: -50.0,
        delay: 100e-9,
        rise: 1e-9,
        fall: 1e-9,
        on: 1e-3,
        period: 2e-3,
        ..Waveform::default()
    };
    c.voltage("P", "0", pulse, "i(p)").unwrap();
    c.resistor("P", "A", 1000.0).unwrap();
    let d = DiodeParams {
        is: 1e-14,
        tt: 1e-6,
        ..DiodeParams::default()
    };
    c.diode_model("A", "0", &d).unwrap();
    (c, settings(400e-9, 0.5e-9, false))
}

/// `sf_npn`: NPN with base and collector resistors.
fn sf_npn() -> (Circuit, Settings) {
    let mut c = Circuit::new();
    c.voltage("VCC", "0", dc(5.0), "i(vcc)").unwrap();
    c.resistor("VCC", "B", 1000.0).unwrap();
    c.resistor("VCC", "C", 1000.0).unwrap();
    c.npn("C", "B", "0", 1e-15, 100.0, 1.0, 0.02585).unwrap();
    (c, settings(1e-5, 1e-6, false))
}

/// `sf_gmin`: NMOS source follower into an RC.
fn sf_gmin() -> (Circuit, Settings) {
    let mut c = Circuit::new();
    c.voltage("VDD", "0", dc(12.0), "i(vdd)").unwrap();
    c.voltage("G", "0", dc(0.0), "").unwrap();
    c.nmos("VDD", "G", "S", 0.1, 2.0, 0.0).unwrap();
    c.capacitor("S", "X", 1e-9).unwrap();
    c.resistor("X", "0", 1000.0).unwrap();
    (c, settings(1e-6, 1e-7, false))
}

/// `sf_zener`: diode with breakdown, reverse biased.
fn sf_zener() -> (Circuit, Settings) {
    let mut c = Circuit::new();
    c.voltage("P", "0", dc(-10.0), "i(p)").unwrap();
    c.resistor("P", "A", 1000.0).unwrap();
    let m = DiodeParams {
        is: 1e-14,
        bv: 5.1,
        ibv: 1e-3,
        ..DiodeParams::default()
    };
    c.diode_model("A", "0", &m).unwrap();
    (c, settings(1e-5, 1e-6, false))
}

fn cases() -> Vec<(&'static str, Circuit, Settings)> {
    let mut v = Vec::new();
    for (name, (c, s)) in [
        ("models_operating_point", models_operating_point()),
        ("sf_tt_recovery", sf_tt_recovery()),
        ("sf_npn", sf_npn()),
        ("sf_gmin", sf_gmin()),
        ("sf_zener", sf_zener()),
    ] {
        v.push((name, c, s));
    }
    v
}

fn converged(c: &Circuit, s: &Settings) -> OperatingPoint {
    match c.operating_point(s).unwrap() {
        OpOutcome::Converged(op) => op,
        other @ OpOutcome::NotConverged { .. } => panic!("not converged: {other:?}"),
    }
}

/// Error when `op` and the transient start `sample` differ by more than 1e-9 relative
/// (R4); probed voltage source currents are the first `op.currents.len()` probes.
fn compare(op: &OperatingPoint, sample: &Sample, probes: &[String]) -> Result<(), String> {
    let close = |a: f64, b: f64| (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1e-30);
    for (k, (name, v)) in op.voltages.iter().enumerate() {
        let t0 = sample.volts[k + 1];
        if !close(*v, t0) {
            return Err(format!("v({name}): op {v}, transient {t0}"));
        }
    }
    for (name, a) in &op.currents {
        let k = probes
            .iter()
            .position(|p| p == name)
            .ok_or("probe missing")?;
        let t0 = sample.amps[k];
        if !close(*a, t0) {
            return Err(format!("{name}: op {a}, transient {t0}"));
        }
    }
    Ok(())
}

#[test]
fn c4_operating_point_equals_the_transient_start() {
    for (name, c, s) in cases() {
        let op = converged(&c, &s);
        let r = c.run(&s).unwrap();
        assert!(
            r.operating_point,
            "{name}: transient found its operating point"
        );
        assert_eq!(compare(&op, &r.samples[0], &r.currents), Ok(()), "{name}");
        // Same code: the values are even bit-identical.
        for (k, (_, v)) in op.voltages.iter().enumerate() {
            assert_eq!(v.to_bits(), r.samples[0].volts[k + 1].to_bits(), "{name}");
        }
        assert!(!op.voltages.is_empty() && !op.currents.is_empty(), "{name}");
    }
}

#[test]
fn c10_changed_value_fails_the_compare() {
    let (c, s) = sf_npn();
    let op = converged(&c, &s);
    let r = c.run(&s).unwrap();
    let mut changed = r.samples[0].clone();
    changed.volts[1] *= 1.0 + 1e-6;
    let e = compare(&op, &changed, &r.currents).expect_err("1e-6 is more than 1e-9");
    assert!(
        e.starts_with("v(VCC): op ") || e.starts_with("v(B): op "),
        "{e}"
    );
    let mut changed = r.samples[0].clone();
    changed.amps[0] *= 1.0 + 1e-6;
    let e = compare(&op, &changed, &r.currents).expect_err("current changed");
    assert!(e.starts_with("i(vcc): op "), "{e}");
}

#[test]
fn divider_values_and_no_aid() {
    let mut c = Circuit::new();
    c.voltage("in", "0", dc(10.0), "i(v1)").unwrap();
    c.resistor("in", "mid", 1e3).unwrap();
    c.resistor("mid", "0", 1e3).unwrap();
    let op = converged(&c, &Settings::default());
    assert_eq!(op.voltages[0].0, "in");
    assert!((op.voltages[1].1 - 5.0).abs() < 1e-6);
    assert!((op.currents[0].1 + 5e-3).abs() < 1e-9);
    assert_eq!(op.aid, None);
}

#[test]
fn only_voltage_source_currents_are_listed() {
    let (c, s) = models_operating_point();
    let op = converged(&c, &s);
    assert_eq!(op.currents.len(), 1);
    assert_eq!(op.currents[0].0, "i(vs)");
}

#[test]
fn not_converged_names_the_node() {
    // i = atan(v - 5) into node x: Newton from 0 V overshoots ever further; no
    // capacitor, so the continuation cannot damp it.
    let mut c = Circuit::new();
    c.behavioural_current(
        "x",
        "0",
        &["x"],
        Box::new(|v: &[f64]| lohuwika_math::atan(v[0] - 5.0)),
        "",
    )
    .unwrap();
    c.resistor("x", "0", 1e6).unwrap();
    let s = Settings {
        newton_max: 10,
        ..Settings::default()
    };
    match c.operating_point(&s).unwrap() {
        OpOutcome::NotConverged { residual, at } => {
            assert_eq!(at, "x");
            assert!(residual > 1.0, "{residual}");
        }
        other @ OpOutcome::Converged(_) => panic!("expected no convergence: {other:?}"),
    }
}

#[test]
fn singular_matrix_stays_an_error() {
    let mut c = Circuit::new();
    c.voltage("a", "0", dc(5.0), "i(v1)").unwrap();
    c.voltage("a", "0", dc(3.0), "i(v2)").unwrap();
    c.resistor("a", "0", 1e3).unwrap();
    let e = c.operating_point(&Settings::default()).unwrap_err();
    assert!(
        e.message()
            .starts_with("MNA singular or ill-conditioned matrix"),
        "{e}"
    );
}

#[test]
fn invalid_settings_are_an_error() {
    let mut c = Circuit::new();
    c.voltage("a", "0", dc(1.0), "").unwrap();
    c.resistor("a", "0", 1.0).unwrap();
    let s = Settings {
        stop: 0.0,
        ..Settings::default()
    };
    assert_eq!(
        c.operating_point(&s).unwrap_err().message(),
        "invalid solver settings"
    );
}

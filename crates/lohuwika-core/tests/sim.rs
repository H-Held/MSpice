// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Port of tests/sim_test.cpp (ctest `transient_rc_rlc_diode`): RC, RLC, diode and NMOS
//! smoke and regression scenarios with the C++ tolerances.
#![allow(clippy::disallowed_methods)] // LoHuWiKa#009 R3: std maths only for independent reference values, not for engine input
#![allow(clippy::unwrap_used, clippy::float_cmp)]

use lohuwika_core::sim::circuit::{Circuit, LteMethod, Method, Settings, Waveform};

fn dc(v: f64) -> Waveform {
    Waveform {
        high: v,
        ..Waveform::default()
    }
}

#[test]
fn rc_fixed_adaptive_reuse_and_bdf2() {
    let mut rc = Circuit::new();
    rc.voltage("VIN", "0", dc(5.0), "").unwrap();
    rc.resistor("VIN", "OUT", 1000.0).unwrap();
    rc.capacitor("OUT", "0", 1e-6).unwrap();
    let mut s = Settings {
        stop: 0.005,
        max_step: 1e-5,
        method: Method::Trapezoid,
        ..Settings::default()
    };
    let r = rc.run(&s).unwrap();
    assert!(r.accepted > 490, "fixed step count {}", r.accepted);
    let expected = 5.0 * (1.0 - (-5.0_f64).exp());
    assert!((r.samples.last().unwrap().volts[2] - expected).abs() <= 0.03);

    s.adaptive = true;
    let ra = rc.run(&s).unwrap();
    assert!(
        (ra.samples.last().unwrap().volts[2] - expected).abs() <= 0.03,
        "adaptive"
    );

    s.adaptive = false;
    s.reuse_matrix = true;
    let rf = rc.run(&s).unwrap();
    assert!(
        rf.matrix_reuses >= 10 && rf.samples.len() == r.samples.len(),
        "reuse statistics"
    );
    for (a, b) in r.samples.iter().zip(&rf.samples) {
        assert!(
            (a.volts[2] - b.volts[2]).abs() <= 1e-10,
            "reuse changes the waveform"
        );
    }

    s.method = Method::BDF2;
    s.reuse_matrix = false;
    let rb = rc.run(&s).unwrap();
    assert!(
        (rb.samples.last().unwrap().volts[2] - expected).abs() <= 0.03,
        "bdf2"
    );
    s.method = Method::Trapezoid;
}

#[test]
fn rlc_is_finite() {
    let mut rlc = Circuit::new();
    rlc.voltage("P", "0", dc(1.0), "").unwrap();
    rlc.resistor("P", "Q", 100.0).unwrap();
    rlc.inductor("Q", "OUT", 0.01, "").unwrap();
    rlc.capacitor("OUT", "0", 1e-6).unwrap();
    let s = Settings {
        stop: 0.005,
        max_step: 1e-5,
        ..Settings::default()
    };
    let rr = rlc.run(&s).unwrap();
    assert!(rr.samples.last().unwrap().volts[3].is_finite());
}

#[test]
fn diode_forward_voltage_in_range() {
    let mut diode = Circuit::new();
    diode.voltage("P", "0", dc(5.0), "").unwrap();
    diode.resistor("P", "Q", 1000.0).unwrap();
    diode.diode("Q", "0", 1e-12, 0.02585).unwrap();
    let s = Settings {
        stop: 0.001,
        max_step: 1e-5,
        ..Settings::default()
    };
    let rd = diode.run(&s).unwrap();
    let v = rd.samples.last().unwrap().volts[2];
    assert!(v > 0.3 && v < 1.0, "diode voltage {v}");
}

#[test]
fn nmos_drain_between_rails() {
    let mut mos = Circuit::new();
    mos.voltage("SUP", "0", dc(5.0), "").unwrap();
    mos.voltage("GATE", "0", dc(5.0), "").unwrap();
    mos.resistor("SUP", "DRAIN", 100.0).unwrap();
    mos.nmos("DRAIN", "GATE", "0", 0.02, 2.0, 0.0).unwrap();
    let s = Settings {
        stop: 0.001,
        max_step: 1e-5,
        ..Settings::default()
    };
    let rm = mos.run(&s).unwrap();
    let v = rm.samples.last().unwrap().volts[3];
    assert!(v > 0.0 && v < 5.0, "drain {v}");
}

#[test]
fn invalid_settings_are_rejected() {
    let c = Circuit::new();
    let err = c
        .run(&Settings {
            stop: 0.0,
            ..Settings::default()
        })
        .unwrap_err();
    assert_eq!(err.message(), "invalid solver settings");
    let err = c
        .run(&Settings {
            rel_tol: -1.0,
            ..Settings::default()
        })
        .unwrap_err();
    assert_eq!(err.message(), "invalid solver settings");
}

#[test]
fn empty_circuit_is_an_error() {
    let c = Circuit::new();
    let err = c.run(&Settings::default()).unwrap_err();
    assert_eq!(err.message(), "empty circuit");
}

/// Diode clamping a capacitor charged through a resistor: Newton works on every step.
fn diode_rc() -> Circuit {
    let mut c = Circuit::new();
    c.voltage("P", "0", dc(5.0), "").unwrap();
    c.resistor("P", "Q", 1000.0).unwrap();
    c.capacitor("Q", "0", 1e-7).unwrap();
    c.diode("Q", "0", 1e-12, 0.02585).unwrap();
    c
}

/// LoHuWiKa#048: `reuse_jacobian` (simplified Newton, reworked by LoHuWiKa#007) had no test. It
/// must take the reused-LU path (other iteration count) and keep the waveform.
#[test]
fn reuse_jacobian_keeps_the_waveform() {
    let c = diode_rc();
    let s = Settings {
        stop: 0.001,
        max_step: 1e-5,
        ..Settings::default()
    };
    let full = c.run(&s).unwrap();
    let simplified = c
        .run(&Settings {
            reuse_jacobian: true,
            ..s.clone()
        })
        .unwrap();
    assert_ne!(
        full.newton_iterations, simplified.newton_iterations,
        "reused-LU path not taken"
    );
    assert_eq!(full.samples.len(), simplified.samples.len());
    // Both stop Newton once the update is below abs_tol + rel_tol * |v|.
    for (a, b) in full.samples.iter().zip(&simplified.samples) {
        let limit = s.abs_tol + s.rel_tol * a.volts[2].abs();
        assert!(
            (a.volts[2] - b.volts[2]).abs() <= limit,
            "t {}: {} vs {}",
            a.time,
            a.volts[2],
            b.volts[2]
        );
    }
}

/// LoHuWiKa#048: `lte_chgtol` had no test. With the predictor LTE it sets a floor
/// `chgtol / C` on the error norm of small-capacitance nodes: a large value needs fewer
/// steps; a node above `lte_chgtol_cmax` or a tiny value keeps the plain control.
#[test]
fn lte_chgtol_floor_applies_to_small_capacitance_nodes_only() {
    let c = diode_rc();
    let run = |chgtol: f64, cmax: f64| {
        c.run(&Settings {
            stop: 0.001,
            max_step: 1e-4,
            adaptive: true,
            lte_method: LteMethod::Predictor,
            lte_chgtol: chgtol,
            lte_chgtol_cmax: cmax,
            ..Settings::default()
        })
        .unwrap()
    };
    let plain = run(0.0, 1e-6);
    let loose = run(1e-9, 1e-6);
    assert!(
        loose.accepted < plain.accepted,
        "floor 0.01 V: {} accepted, plain {}",
        loose.accepted,
        plain.accepted
    );
    let v = loose.samples.last().unwrap().volts[2];
    assert!(
        (v - plain.samples.last().unwrap().volts[2]).abs() < 0.01,
        "{v}"
    );
    // Node capacitance 1e-7 F above cmax: no floor, same run as without chgtol.
    let excluded = run(1e-9, 1e-8);
    assert_eq!(excluded.accepted, plain.accepted);
    assert_eq!(
        excluded.samples.last().unwrap().volts[2],
        plain.samples.last().unwrap().volts[2]
    );
    // Floor 1e-5 V below the plain norm: no effect.
    let tiny = run(1e-12, 1e-6);
    assert_eq!(tiny.accepted, plain.accepted);
}

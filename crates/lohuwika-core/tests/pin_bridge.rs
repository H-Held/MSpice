// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Port of tests/pin_bridge_test.cpp (ctest `pin_bridge_events`): edge ordering, PWM timing,
#![allow(clippy::unwrap_used, clippy::float_cmp)]
//! hysteresis and deterministic jitter, plus the negative cases of the C++ API.

use lohuwika_core::firmware::{InputCharacteristics, OutputCharacteristics, PinBridge};
use lohuwika_core::Error;

fn out(low: f64, high: f64, ohms: f64, rise: f64, fall: f64) -> OutputCharacteristics {
    OutputCharacteristics {
        low_v: low,
        high_v: high,
        ohms,
        rise_s: rise,
        fall_s: fall,
    }
}

#[test]
fn edges_pwm_and_hysteresis() {
    let mut p = PinBridge::new();
    p.configure_output(5, out(0.0, 3.3, 40.0, 1e-6, 1e-6))
        .unwrap();
    for i in 0..4 {
        let t = f64::from(i) * 1e-3;
        p.add_edge(t, 5, true).unwrap();
        p.add_edge(t + 0.3e-3, 5, false).unwrap();
    }
    p.finalize();
    assert_eq!(p.events().len(), 8);
    assert!(!p.logic_at(5, 0.00031));
    assert!(p.logic_at(5, 0.00101));
    assert!((p.voltage_at(5, 0.0010005) - 1.65).abs() < 0.001);

    let th = InputCharacteristics::default();
    assert!(!p.sample_input(4, 0.5, th, 0.0).unwrap());
    assert!(p.sample_input(4, 2.1, th, 0.001).unwrap());
    assert!(p.sample_input(4, 1.4, th, 0.0).unwrap());
    assert!(!p.sample_input(4, 0.3, th, 0.002).unwrap());
    assert_eq!(p.input_events().len(), 2);
    assert!(p.input_events()[0].high);
    assert!(!p.input_events()[1].high);
    assert!((p.input_events()[1].time - 0.002).abs() <= 1e-12);
}

#[test]
fn overlapping_transitions() {
    let mut overlap = PinBridge::new();
    overlap
        .configure_output(9, out(0.0, 3.3, 40.0, 1e-6, 1e-6))
        .unwrap();
    overlap.add_edge(0.0, 9, true).unwrap();
    overlap.add_edge(0.5e-6, 9, false).unwrap();
    overlap.finalize();
    assert!((overlap.voltage_at(9, 0.5e-6) - 1.65).abs() <= 1e-9);
    assert!((overlap.voltage_at(9, 0.75e-6) - 1.2375).abs() <= 1e-9);
}

#[test]
fn jitter_is_reproducible() {
    let mut a = PinBridge::new();
    let mut b = PinBridge::new();
    a.jitter(1e-6, 42).unwrap();
    b.jitter(1e-6, 42).unwrap();
    for i in 0..20 {
        let t = f64::from(i) * 1e-3;
        a.add_edge(t, 3, true).unwrap();
        b.add_edge(t, 3, true).unwrap();
    }
    a.finalize();
    b.finalize();
    for (x, y) in a.events().iter().zip(b.events()) {
        assert_eq!(x.time, y.time);
    }
}

#[test]
fn negative_inputs_are_rejected_with_messages() {
    let mut p = PinBridge::new();
    let err = p
        .configure_output(-1, out(0.0, 3.3, 40.0, 1e-6, 1e-6))
        .unwrap_err();
    assert_eq!(
        err,
        Error::InvalidArgument("invalid output characteristics".into())
    );
    let err = p
        .configure_output(1, out(0.0, 3.3, 0.0, 1e-6, 1e-6))
        .unwrap_err();
    assert_eq!(err.message(), "invalid output characteristics");
    assert_eq!(
        p.add_edge(-1.0, 1, true).unwrap_err().message(),
        "invalid pin edge"
    );
    assert_eq!(
        p.add_edge(f64::NAN, 1, true).unwrap_err().message(),
        "invalid pin edge"
    );
    assert_eq!(
        p.add_edge(1.0, -2, true).unwrap_err().message(),
        "invalid pin edge"
    );
    let bad = InputCharacteristics {
        low_v: 2.0,
        high_v: 2.0,
    };
    assert_eq!(
        p.sample_input(1, 1.0, bad, 0.0).unwrap_err().message(),
        "invalid Schmitt thresholds"
    );
    assert_eq!(
        p.sample_input(1, f64::INFINITY, InputCharacteristics::default(), 0.0)
            .unwrap_err()
            .message(),
        "invalid sample voltage or time"
    );
    assert_eq!(
        p.sample_input(1, 1.0, InputCharacteristics::default(), -1.0)
            .unwrap_err()
            .message(),
        "invalid sample voltage or time"
    );
    assert_eq!(p.jitter(-1.0, 1).unwrap_err().message(), "invalid jitter");
    assert_eq!(
        p.jitter(f64::NAN, 1).unwrap_err().message(),
        "invalid jitter"
    );
}

#[test]
fn next_edge_and_defaults() {
    let mut p = PinBridge::new();
    p.add_edge(2e-3, 0, true).unwrap();
    p.add_edge(1e-3, 0, false).unwrap();
    p.finalize();
    assert_eq!(p.next_edge(0.0), 1e-3);
    assert_eq!(p.next_edge(1e-3), 2e-3);
    assert!(p.next_edge(2e-3).is_infinite());
    // Unconfigured pins use the default output stage (0 V / 3.3 V, 5 ns).
    assert_eq!(p.voltage_at(7, 1.0), 0.0);
}

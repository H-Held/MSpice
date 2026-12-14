// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Port of tests/trace_test.cpp (ctest `analog_pin_trace_breakpoints`): physical slew, exact
//! breakpoints, and finite-impedance analog stimulation through a trace driver.
#![allow(clippy::unwrap_used, clippy::float_cmp)]

use lohuwika_core::sim::circuit::{Circuit, Settings, WavePoint, Waveform};
use lohuwika_core::Error;

fn wp(points: &[(f64, f64)]) -> Vec<WavePoint> {
    points
        .iter()
        .map(|&(time, volts)| WavePoint { time, volts })
        .collect()
}

#[test]
fn trace_slew_breakpoints_and_driver() {
    let points = wp(&[
        (0.0, 0.0),
        (0.0002, 0.0),
        (0.0002001, 3.3),
        (0.0006, 3.3),
        (0.0006001, 0.0),
    ]);
    let trace = Waveform {
        trace: points.clone(),
        ..Waveform::default()
    };
    assert!(
        (trace.at(0.00020005) - 1.65).abs() <= 0.001,
        "slew midpoint"
    );
    assert!(
        (trace.next_event(0.0002) - 0.0002001).abs() <= 1e-12,
        "next vertex"
    );

    let mut c = Circuit::new();
    c.trace_driver("OUT", "DRIVE", &points, 40.0).unwrap();
    c.resistor("OUT", "0", 1000.0).unwrap();
    c.capacitor("OUT", "0", 1e-8).unwrap();
    let r = c
        .run(&Settings {
            stop: 0.001,
            max_step: 1e-5,
            adaptive: false,
            ..Settings::default()
        })
        .unwrap();
    assert!(
        r.samples.last().unwrap().volts[1] <= 0.1,
        "output returns to 0 V"
    );
    assert!(
        r.samples.iter().any(|s| (s.time - 0.0002).abs() < 1e-12),
        "sample on the breakpoint"
    );

    let err = c
        .trace_driver("OUT", "BAD", &wp(&[(0.0, 1.0), (-1.0, 0.0)]), 40.0)
        .unwrap_err();
    assert!(
        matches!(err, Error::InvalidArgument(_)),
        "negative trace time rejected"
    );
}

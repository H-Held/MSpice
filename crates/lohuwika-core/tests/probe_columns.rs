// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! LoHuWiKa#051 C1: one current per listed probe in every sample, for a mix of probed
//! behavioural current source, voltage source, inductor and LED.

use lohuwika_core::sim::circuit::{Circuit, LedCurve, Settings, Waveform};

#[test]
fn every_sample_has_one_current_per_probe() {
    let mut c = Circuit::new();
    let dc = Waveform {
        high: 5.0,
        ..Waveform::default()
    };
    c.voltage("a", "0", dc, "VA").expect("source");
    c.resistor("a", "b", 1e3).expect("resistor");
    c.behavioural_current("b", "0", &["b"], Box::new(|v: &[f64]| v[0] * 1e-4), "BI")
        .expect("bi");
    c.inductor("b", "c", 1e-3, "L1").expect("inductor");
    c.resistor("c", "0", 100.0).expect("load");
    c.resistor("a", "d", 470.0).expect("led resistor");
    let curve = LedCurve {
        k: 1.0,
        u0: 2.0,
        s: 0.1,
        p: 2.0,
        ..LedCurve::default()
    };
    c.led_strand("d", "0", &curve, "LED").expect("led");
    let r = c
        .run(&Settings {
            stop: 1e-4,
            max_step: 1e-6,
            ..Settings::default()
        })
        .expect("run");
    assert_eq!(r.currents.len(), 4, "{:?}", r.currents);
    assert!(!r.samples.is_empty());
    for s in &r.samples {
        assert_eq!(s.amps.len(), r.currents.len(), "t = {}", s.time);
    }
    let bi = r
        .currents
        .iter()
        .position(|n| n == "BI")
        .expect("BI column");
    let last = r.samples.last().expect("sample");
    let vb = last.volts[r.nodes.iter().position(|n| n == "b").expect("node b")];
    assert!((last.amps[bi] - vb * 1e-4).abs() < 1e-12);
}

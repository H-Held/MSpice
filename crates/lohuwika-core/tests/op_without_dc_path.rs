// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! A current into a node without a DC path has no operating point: the transient starts from
//! 0 V, not from the voltage the helper conductance of 1e-12 S needs (1 uA: 1e6 V).
//! LoHuWiKa#179.
#![allow(clippy::unwrap_used)]

use lohuwika_core::sim::circuit::{Circuit, LteMethod, Settings, SimResult, Waveform, Winding};

fn run(c: &Circuit, compiled: bool) -> SimResult {
    let s = Settings {
        stop: 1e-3,
        max_step: 1e-6,
        adaptive: true,
        operating_point: true,
        lte_method: LteMethod::Predictor,
        newton_max: 10,
        newton_cut: 8.0,
        predict_guess: true,
        compiled,
        ..Settings::default()
    };
    c.run(&s).unwrap()
}

fn volts(r: &SimResult, node: &str, last: bool) -> f64 {
    let k = r.nodes.iter().position(|n| n == node).unwrap();
    let s = if last {
        r.samples.last()
    } else {
        r.samples.first()
    };
    s.unwrap().volts[k]
}

#[test]
fn current_into_a_capacitor_starts_from_zero() {
    let mut c = Circuit::new();
    c.current("0", "ci", 1e-6).unwrap();
    c.capacitor("ci", "0", 1e-8).unwrap();
    for compiled in [false, true] {
        let r = run(&c, compiled);
        assert!(!r.operating_point, "compiled {compiled}");
        assert_eq!(
            r.warning,
            "Operating point not found; transient starts from 0 V."
        );
        // i t / C = 0.1 V.
        assert!((volts(&r, "ci", true) - 0.1).abs() < 1e-3);
    }
}

/// Negative: a real operating point above 1 kV stays.
#[test]
fn high_voltage_with_a_dc_path_keeps_its_operating_point() {
    let mut c = Circuit::new();
    c.current("0", "hv", 1e-3).unwrap();
    c.resistor("hv", "0", 5e6).unwrap();
    c.capacitor("hv", "0", 1e-9).unwrap();
    let supply = Waveform {
        high: 2e4,
        ..Waveform::default()
    };
    c.voltage("s", "0", supply, "").unwrap();
    c.resistor("s", "d", 1e6).unwrap();
    c.resistor("d", "0", 1e6).unwrap();
    for compiled in [false, true] {
        let r = run(&c, compiled);
        assert!(r.operating_point, "compiled {compiled}: {}", r.warning);
        assert!((volts(&r, "hv", false) - 5e3).abs() < 1.0);
        assert!((volts(&r, "d", false) - 1e4).abs() < 1.0);
    }
}

/// LoHuWiKa#180: 1 V across a winding without resistance, loaded second winding.
#[test]
fn coupled_inductors_at_a_source_start_from_zero() {
    let mut c = Circuit::new();
    let one = Waveform {
        high: 1.0,
        ..Waveform::default()
    };
    c.voltage("in", "0", one, "i(v1)").unwrap();
    let winding = |a| Winding {
        a,
        b: "0",
        henries: 1e-3,
        probe: "",
    };
    c.coupled_inductors(winding("in"), winding("s"), 0.9)
        .unwrap();
    c.resistor("s", "0", 1e3).unwrap();
    for compiled in [false, true] {
        let r = run(&c, compiled);
        assert!(!r.operating_point, "compiled {compiled}");
        let last = r.samples.last().unwrap().amps[0];
        // 1 V * 1 ms / 1 mH, plus the load of about 0.8 mA.
        assert!((last + 1.0).abs() < 0.01, "{last}");
    }
}

// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Circuit features added for library parts (LoHuWiKa#010): net aliases, switches that settle
//! in the operating point, Early effect.

#![allow(clippy::unwrap_used)]

use lohuwika_core::sim::circuit::{BjtParams, Circuit, OpOutcome, Settings, Waveform};

fn dc(volts: f64) -> Waveform {
    Waveform {
        low: volts,
        high: volts,
        ..Waveform::default()
    }
}

fn voltages(c: &Circuit) -> Vec<(String, f64)> {
    match c.operating_point(&Settings::default()).unwrap() {
        OpOutcome::Converged(op) => op.voltages,
        OpOutcome::NotConverged { residual, at } => panic!("not converged: {residual} at {at}"),
    }
}

#[test]
fn alias_net_is_the_same_node() {
    let mut c = Circuit::new();
    c.alias_net("b", "a").unwrap();
    c.alias_net("z", "0").unwrap();
    c.voltage("a", "z", dc(2.0), "i(v1)").unwrap();
    c.resistor("b", "0", 2.0).unwrap();
    assert_eq!(c.node_names(), ["0", "a"]);
    let OpOutcome::Converged(op) = c.operating_point(&Settings::default()).unwrap() else {
        panic!("not converged");
    };
    assert!((op.currents[0].1 + 1.0).abs() < 1e-9);
}

#[test]
fn alias_net_rejects_used_nets_ground_and_loops() {
    let mut c = Circuit::new();
    c.resistor("a", "0", 1.0).unwrap();
    c.alias_net("b", "a").unwrap();
    for (net, target) in [("a", "c"), ("0", "a"), ("b", "c"), ("d", "d")] {
        let e = c.alias_net(net, target).unwrap_err();
        assert_eq!(
            e.message(),
            format!("net {net} cannot become an alias of {target}")
        );
    }
    let mut c = Circuit::new();
    c.alias_net("b", "a").unwrap();
    assert!(c.alias_net("a", "b").is_err());
}

/// 1 A through a switch whose control is above the threshold from the start.
fn switch(settle: bool) -> f64 {
    let mut c = Circuit::new();
    c.voltage("cp", "0", dc(5.0), "").unwrap();
    c.current("0", "p", 1e-3).unwrap();
    c.voltage_switch("p", "0", "cp", "0", 1.0, 1e3, 2.5, 0.1, false)
        .unwrap();
    if settle {
        c.settle_switch().unwrap();
    }
    voltages(&c)[1].1
}

#[test]
fn switch_settles_only_when_asked() {
    assert!((switch(true) - 1e-3).abs() < 1e-9);
    assert!((switch(false) - 1.0).abs() < 1e-6);
}

#[test]
fn settle_switch_needs_a_switch() {
    let mut c = Circuit::new();
    c.resistor("a", "0", 1.0).unwrap();
    let e = c.settle_switch().unwrap_err();
    assert_eq!(e.message(), "settle_switch needs a switch as last device");
}

/// The closed switch pulls its own control below the threshold: no stable state.
#[test]
fn switch_without_stable_state_is_not_converged() {
    let mut c = Circuit::new();
    c.voltage("vcc", "0", dc(5.0), "").unwrap();
    c.resistor("vcc", "x", 1e3).unwrap();
    c.voltage_switch("x", "0", "x", "0", 1.0, 1e9, 2.5, 0.0, false)
        .unwrap();
    c.settle_switch().unwrap();
    let e = c.operating_point(&Settings::default()).unwrap_err();
    assert_eq!(e.message(), "operating point: a switch does not settle");
}

#[test]
fn early_effect_raises_collector_current() {
    let ic = |vaf: f64, var: f64| {
        let mut c = Circuit::new();
        c.voltage("b", "0", dc(0.65), "").unwrap();
        c.voltage("c", "0", dc(10.65), "i(vc)").unwrap();
        let m = BjtParams {
            vaf,
            var,
            ..BjtParams::default()
        };
        c.npn_model("c", "b", "0", &m).unwrap();
        match c.operating_point(&Settings::default()).unwrap() {
            OpOutcome::Converged(op) => -op.currents[0].1,
            OpOutcome::NotConverged { .. } => panic!("not converged"),
        }
    };
    let ideal = ic(0.0, 0.0);
    // Vbc = -10 V, VAF = 100 V: factor 1.1; Vbe = 0.65 V, VAR = 6.5 V: factor 0.9.
    assert!((ic(100.0, 0.0) / ideal - 1.1).abs() < 1e-6);
    assert!((ic(0.0, 6.5) / ideal - 0.9).abs() < 1e-6);
}

#[test]
fn early_voltage_must_not_be_negative() {
    let m = BjtParams {
        vaf: -1.0,
        ..BjtParams::default()
    };
    let e = Circuit::new().npn_model("c", "b", "0", &m).unwrap_err();
    assert_eq!(
        e.message(),
        "Early voltages vaf and var must be finite and not negative"
    );
}

/// The meter reads the device current exactly; a plain ammeter also reads the leakage
/// conductance (1 pS) of its second node.
#[test]
fn meter_reads_without_leakage() {
    let current = |meter: bool| {
        let mut c = Circuit::new();
        c.voltage("a", "0", dc(1.0), "").unwrap();
        let control = if meter {
            c.meter("a", "b").unwrap()
        } else {
            c.ammeter("a", "b").unwrap()
        };
        c.resistor("b", "0", 1e12).unwrap();
        c.probe_current(&control, "m").unwrap();
        let OpOutcome::Converged(op) = c.operating_point(&Settings::default()).unwrap() else {
            panic!("no operating point");
        };
        let hit = op.currents.iter().find(|(n, _)| n == "m");
        hit.map(|(_, v)| *v).unwrap()
    };
    assert!(
        (current(true) / 1e-12 - 1.0).abs() < 1e-3,
        "{}",
        current(true)
    );
    assert!(current(false) > 1.5e-12, "{}", current(false));
}

#[test]
fn meter_needs_a_new_net() {
    let mut c = Circuit::new();
    c.resistor("a", "b", 1.0).unwrap();
    for net in ["b", "0"] {
        let e = c.meter("a", net).unwrap_err();
        assert_eq!(e.message(), format!("meter needs a new net, got {net}"));
    }
}

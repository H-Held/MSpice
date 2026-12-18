// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Circuits with library parts on the compiled solver (LoHuWiKa#163).
//!
//! Every circuit with library parts asks for operating point retries
//! (`Circuit::retry_operating_point`); before LoHuWiKa#163 that alone sent it to the general
//! solver. Limit as R3: `10 * (reltol * max |v| + abstol)` per node.

use lohuwika_core::sim::circuit::SimResult;
use lohuwika_spice::import::{ImportOptions, Simulation};
use lohuwika_spice::netlist::{flatten_with_parts, read_spice_text, FlattenOptions, ReadOptions};
use lohuwika_spice::parts::{build_simulation_with_parts, PartLibrary};

const LIBRARY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../library");

/// Non-inverting amplifier, gain 10, with the library op-amp and two library capacitors.
const AMPLIFIER: &str = "amplifier with library parts
V1 vp 0 5
V2 vn 0 -5
V3 src 0 SIN(0 0.1 1k)
R3 src in 1k
X2 in 0 generic_capacitor capacitance=10n
X1 in fb out vp vn generic_opamp
R1 out fb 9k
R2 fb 0 1k
X3 out 0 generic_capacitor capacitance=1n +esr esr=0.1
.tran 10u 2m
.end
";

/// Library switch and comparator, both closed by their control voltage at t = 0: the
/// operating point must settle them (`Circuit::settle_switch`); they start open.
const SWITCHES: &str = "settling switches
V1 vcc 0 5
V2 c 0 PULSE(5 0 1m 1u 1u 1 2)
R1 vcc b 1k
X1 b 0 c 0 generic_switch
V3 inp 0 SIN(2 0.2 1k)
V4 inn 0 2.5
R2 vcc out 10k
X2 inp inn out vcc 0 generic_comparator
.tran 10u 2m
.end
";

fn build(text: &str) -> Simulation {
    let library = PartLibrary::load(&[LIBRARY.to_owned()]).expect("library");
    assert_eq!(library.errors().count(), 0, "library has errors");
    let deck = read_spice_text(text, ".", "x.cir", &ReadOptions::default());
    let flat = flatten_with_parts(&deck, &FlattenOptions::default());
    build_simulation_with_parts(&flat, &library, &ImportOptions::default()).expect("netlist")
}

/// Largest node error of `got` against `want` at the first and the last time, as a share
/// of the R3 limit.
fn worst(got: &SimResult, want: &SimResult, rel_tol: f64, abs_tol: f64) -> f64 {
    let mut worst = 0.0_f64;
    for k in 1..want.nodes.len() {
        let top = want
            .samples
            .iter()
            .map(|s| s.volts[k].abs())
            .fold(0.0, f64::max);
        let limit = 10.0 * (rel_tol * top + abs_tol);
        let ends = |r: &SimResult| {
            let (a, b) = (
                r.samples.first().expect("samples"),
                r.samples.last().expect("samples"),
            );
            [(a.time, a.volts[k]), (b.time, b.volts[k])]
        };
        for ((tg, g), (tw, w)) in ends(got).into_iter().zip(ends(want)) {
            assert!((tg - tw).abs() <= 1e-15, "times {tg} and {tw}");
            worst = worst.max((g - w).abs() / limit);
        }
    }
    worst
}

#[test]
fn library_parts_run_on_the_compiled_solver() {
    let sim = build(AMPLIFIER);
    assert!(sim.settings.compiled);
    let table = sim.circuit.run_table(&sim.settings).expect("run");
    assert_eq!(table.fallback, None);
    let compiled = table.into_samples();
    assert!(compiled.operating_point);
    let mut general = sim.settings.clone();
    general.compiled = false;
    let general = sim.circuit.run(&general).expect("run");
    let s = &sim.settings;
    let share = worst(&compiled, &general, s.rel_tol, s.abs_tol);
    assert!(share <= 1.0, "error {share} of the limit");
}

#[test]
fn settling_switches_run_on_the_compiled_solver() {
    let sim = build(SWITCHES);
    let table = sim.circuit.run_table(&sim.settings).expect("run");
    assert_eq!(table.fallback, None);
    let compiled = table.into_samples();
    let b = compiled
        .nodes
        .iter()
        .position(|n| n == "b")
        .expect("node b");
    let out = compiled
        .nodes
        .iter()
        .position(|n| n == "out")
        .expect("node out");
    // Both start open and close in the operating point: the switch pulls `b` low, the
    // comparator (`inp` below `inn`) pulls `out` low (50 Ohm against 10 kOhm: 25 mV).
    let first = &compiled.samples[0];
    assert!(first.volts[b] < 0.01, "v(b) = {}", first.volts[b]);
    assert!(first.volts[out] < 0.1, "v(out) = {}", first.volts[out]);
    let mut general = sim.settings.clone();
    general.compiled = false;
    let general = sim.circuit.run(&general).expect("run");
    let s = &sim.settings;
    let share = worst(&compiled, &general, s.rel_tol, s.abs_tol);
    assert!(share <= 1.0, "error {share} of the limit");
}

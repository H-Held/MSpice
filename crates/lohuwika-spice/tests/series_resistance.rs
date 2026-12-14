// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! LoHuWiKa#120: series resistances of SPICE models, diode `rs` and BJT `rb`, `re`, `rc`.
//!
//! The netlists in `tests/data/series/` ramp a source slowly in a transient run; the
//! diodes and transistors have no charges, so every sample is a DC point. The references
//! are ngspice DC sweeps of the same netlists (`gen_ngspice.sh`, ngspice 47 with tight
//! tolerances). Limit (R3): 0.5 % of the reference value where it is at least 1 % of the
//! largest value of its column, 0.5 % of that largest value elsewhere (zero crossing of
//! the collector current).

use std::fs;
use std::path::Path;

use lohuwika_core::sim::circuit::SimResult;
use lohuwika_spice::import::{build_simulation, ImportError, ImportOptions, Simulation};
use lohuwika_spice::netlist::{flatten, read_spice_text, FlattenOptions, ReadOptions};

const DATA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/series");
const LIMIT: f64 = 0.005;

fn build(text: &str) -> Result<Simulation, ImportError> {
    let deck = read_spice_text(text, ".", "x.cir", &ReadOptions::default());
    let flat = flatten(&deck, &FlattenOptions::default());
    build_simulation(&flat, &ImportOptions::default())
}

fn rejected(text: &str) -> String {
    match build(text) {
        Ok(_) => panic!("netlist was accepted:\n{text}"),
        Err(e) => e.to_string(),
    }
}

fn netlist(name: &str) -> String {
    fs::read_to_string(Path::new(DATA).join(name)).expect("netlist")
}

fn run(text: &str) -> SimResult {
    let sim = build(text).expect("netlist accepted");
    sim.circuit.run(&sim.settings).expect("run")
}

/// Values of column `name` (`v(<node>)` or `i(<source>)`) per sample.
fn column(r: &SimResult, name: &str) -> Vec<f64> {
    if let Some(node) = name.strip_prefix("v(").and_then(|n| n.strip_suffix(')')) {
        let k = r
            .nodes
            .iter()
            .position(|n| n == node)
            .unwrap_or_else(|| panic!("no node {node}"));
        r.samples.iter().map(|s| s.volts[k]).collect()
    } else {
        let k = r
            .currents
            .iter()
            .position(|c| c == name)
            .unwrap_or_else(|| panic!("no current {name}"));
        r.samples.iter().map(|s| s.amps[k]).collect()
    }
}

/// ngspice table: swept value, then one column per vector.
fn reference(name: &str) -> Vec<Vec<f64>> {
    fs::read_to_string(Path::new(DATA).join(name))
        .expect("reference")
        .lines()
        .skip(2)
        .map(|l| {
            l.split_whitespace()
                .map(|v| v.parse().expect("number"))
                .collect()
        })
        .collect()
}

/// Column `k` of `table` at swept value `x`, linear between the rows.
fn at(table: &[Vec<f64>], x: f64, k: usize) -> f64 {
    let i = table
        .partition_point(|r| r[0] < x)
        .clamp(1, table.len() - 1);
    let (a, b) = (&table[i - 1], &table[i]);
    a[k] + (b[k] - a[k]) * (x - a[0]) / (b[0] - a[0])
}

/// Pairs (LoHuWiKa, reference) that break the limit, as one line each.
fn deviations(what: &str, pairs: &[(f64, f64)]) -> Vec<String> {
    let full = pairs.iter().map(|p| p.1.abs()).fold(0.0, f64::max);
    pairs
        .iter()
        .filter(|(m, n)| {
            let scale = if n.abs() >= 0.01 * full {
                n.abs()
            } else {
                full
            };
            (m - n).abs() > LIMIT * scale
        })
        .map(|(m, n)| format!("{what}: {m} against ngspice {n}"))
        .collect()
}

/// Deviations of the diode netlist `text` from the reference: forward drop `v(a) - v(m)`
/// and breakdown voltage `v(m)`.
fn diode_deviations(text: &str) -> Vec<String> {
    let r = run(text);
    let table = reference("diode_rs.ngspice.txt");
    let (va, vm) = (column(&r, "v(a)"), column(&r, "v(m)"));
    let mut forward = Vec::new();
    let mut breakdown = Vec::new();
    for (k, s) in r.samples.iter().enumerate() {
        // i1: pwl(0 1m 1m 3)
        let i = 1e-3 + (3.0 - 1e-3) * s.time / 1e-3;
        forward.push((va[k] - vm[k], at(&table, i, 1) - at(&table, i, 2)));
        breakdown.push((vm[k], at(&table, i, 2)));
    }
    let mut d = deviations("forward drop", &forward);
    d.extend(deviations("breakdown v(m)", &breakdown));
    d
}

/// Deviations of the BJT netlist `text`: NPN and PNP collector current and base voltage
/// over the collector voltage `v(c)`.
fn bjt_deviations(text: &str) -> Vec<String> {
    let r = run(text);
    let table = reference("bjt_rb_re_rc.ngspice.txt");
    let vc = column(&r, "v(c)");
    let mut d = Vec::new();
    for (k, name) in ["i(vce)", "v(b)", "i(vcp)", "v(bp)"].iter().enumerate() {
        let got = column(&r, name);
        let pairs: Vec<(f64, f64)> = got
            .iter()
            .zip(&vc)
            .map(|(&m, &x)| (m, at(&table, x, k + 1)))
            .collect();
        d.extend(deviations(name, &pairs));
    }
    d
}

/// Count of deviations, with the first few for the failure message.
fn summary(d: &[String]) -> String {
    format!("{} deviations, first: {:?}", d.len(), &d[..d.len().min(3)])
}

/// C1: diode `rs = 0.05`, 1 mA to 3 A forward, the same current in breakdown.
#[test]
fn c1_diode_rs_matches_ngspice() {
    let d = diode_deviations(&netlist("diode_rs.cir"));
    assert!(d.is_empty(), "{}", summary(&d));
}

/// C3: BJT `rb = 10`, `re = 0.5`, `rc = 1`, output curve of NPN and PNP.
#[test]
fn c3_bjt_rb_re_rc_match_ngspice() {
    let d = bjt_deviations(&netlist("bjt_rb_re_rc.cir"));
    assert!(d.is_empty(), "{}", summary(&d));
}

/// The comparison sees each resistance: without it the run leaves the 0.5 % band.
#[test]
fn every_series_resistance_changes_the_curve() {
    let diode = netlist("diode_rs.cir");
    let without = diode.replace(" rs=0.05", "");
    assert_ne!(without, diode);
    assert!(!diode_deviations(&without).is_empty(), "diode without rs");
    let bjt = netlist("bjt_rb_re_rc.cir");
    for p in [" rb=10", " re=0.5", " rc=1"] {
        let without = bjt.replace(p, "");
        assert_ne!(without, bjt);
        assert!(!bjt_deviations(&without).is_empty(), "BJT without{p}");
    }
}

/// C2: `rs = 0` gives exactly the result without `rs` and no internal node.
#[test]
fn c2_zero_resistance_is_the_model_without_it() {
    let base =
        "t\ni1 0 a pwl(0 1m 1m 1)\nd1 a 0 dm\n.model dm d is=1e-9 n=1.5 bv=20\n.tran 1u 1m\n.end\n";
    let zero = base.replace("bv=20", "bv=20 rs=0");
    let (a, b) = (run(base), run(&zero));
    assert_eq!(a, b);
    assert_eq!(b.nodes, ["0", "a"]);

    let bjt = "t\nvc c 0 pwl(0 0 1m 2)\nib 0 b 1m\nq1 c b 0 qn\n.model qn npn is=1e-14 bf=100\n.tran 1u 1m\n.end\n";
    let zero = bjt.replace("bf=100", "bf=100 rb=0 re=0 rc=0");
    let (a, b) = (run(bjt), run(&zero));
    assert_eq!(a, b);
    assert_eq!(b.nodes, ["0", "c", "b"]);
}

/// Internal nodes carry the ngspice names and come after the netlist nets.
#[test]
fn internal_nodes_have_ngspice_names() {
    let r = run(&netlist("diode_rs.cir"));
    assert_eq!(r.nodes, ["0", "a", "m", "d1#internal", "d2#internal"]);
    let r = run(
        "t\nvc c 0 1\nib 0 b 1m\nq1 c b e qn\nre e 0 1\n.model qn npn rb=10 re=0.5 rc=1\n.tran 1u 10u\n.end\n",
    );
    assert_eq!(
        r.nodes,
        ["0", "c", "b", "e", "q1#collector", "q1#base", "q1#emitter"]
    );
    // Only the resistances that are set get a node.
    let r = run("t\nvc c 0 1\nib 0 b 1m\nq1 c b 0 qn\n.model qn npn rb=10\n.tran 1u 10u\n.end\n");
    assert_eq!(r.nodes, ["0", "c", "b", "q1#base"]);
}

/// Operating point (`.op`) uses the same internal node: v(a) = forward drop + rs * I.
#[test]
fn operating_point_includes_the_series_resistance() {
    let text = "t\ni1 0 a 2\nd1 a 0 dm\n.model dm d is=1e-9 n=1 rs=0.1\n.op\n.end\n";
    let sim = build(text).expect("accepted");
    let op = match sim.circuit.operating_point(&sim.settings).expect("op") {
        lohuwika_core::sim::circuit::OpOutcome::Converged(op) => op,
        other => panic!("{other:?}"),
    };
    let v = |n: &str| {
        op.voltages
            .iter()
            .find(|(name, _)| name == n)
            .map(|p| p.1)
            .expect("node")
    };
    assert!(
        ((v("a") - v("d1#internal")) - 0.2).abs() < 1e-9,
        "{:?}",
        op.voltages
    );
}

/// C4: negative values are import errors with element and parameter.
#[test]
fn c4_negative_resistance_is_an_error() {
    assert_eq!(
        rejected(
            "t\nV1 a 0 1\nR1 a 0 1k\nD1 a 0 dm\n.model dm d (is=1e-14 rs=-1)\n.tran 1u 1m\n.end\n"
        ),
        "x.cir:4: error: d1: model parameter 'rs' of model 'dm' must be finite and not negative"
    );
    for p in ["rb", "re", "rc"] {
        assert_eq!(
            rejected(&format!(
                "t\nV1 c 0 1\nI1 0 b 1m\nQ1 c b 0 qm\n.model qm pnp (is=1e-14 {p}=-0.5)\n.tran 1u 1m\n.end\n"
            )),
            format!("x.cir:4: error: q1: model parameter '{p}' of model 'qm' must be finite and not negative")
        );
    }
}

/// C5: an unknown parameter keeps the existing error.
#[test]
fn c5_unknown_parameter_keeps_the_existing_error() {
    assert_eq!(
        rejected("t\nV1 a 0 1\nR1 a 0 1k\nD1 a 0 dm\n.model dm d (is=1e-14 rs=1 xyz=1)\n.tran 1u 1m\n.end\n"),
        "x.cir:4: error: d1: model parameter 'xyz' of model 'dm' is not supported"
    );
    assert_eq!(
        rejected(
            "t\nV1 c 0 1\nI1 0 b 1m\nQ1 c b 0 qm\n.model qm npn (rb=1 rbm=1)\n.tran 1u 1m\n.end\n"
        ),
        "x.cir:4: error: q1: model parameter 'rbm' of model 'qm' is not supported"
    );
}

/// A netlist net with the name of an internal node is an error, not a short circuit.
#[test]
fn net_with_internal_node_name_is_an_error() {
    assert_eq!(
        rejected("t\nI1 0 a 1m\nD1 a 0 dm\nR1 d1#internal 0 1k\n.model dm d (rs=1)\n.tran 1u 1m\n.end\n"),
        "x.cir:3: error: d1: net 'd1#internal' is reserved for the internal node of the series resistance"
    );
    // Without rs the name is free.
    build(
        "t\nI1 0 a 1m\nD1 a 0 dm\nR1 d1#internal 0 1k\n.model dm d (is=1e-14)\n.tran 1u 1m\n.end\n",
    )
    .expect("no internal node without rs");
}

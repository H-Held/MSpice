// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! LoHuWiKa#054: `.meas tran` and `.check` through the CLI (eval C1 to C20).

#![allow(clippy::disallowed_methods)] // std maths only for independent reference values
mod support;

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

use support::{cli, Run, Scratch};

const MEAS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/meas");
const DOC: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/api/measurements.md"
);

fn data(name: &str) -> String {
    format!("{MEAS}/{name}")
}

/// Unique scratch names: tests of one process share the scratch directory.
static N: AtomicUsize = AtomicUsize::new(0);

fn unique(stem: &str) -> String {
    format!("meas-{}-{stem}", N.fetch_add(1, Ordering::Relaxed))
}

/// `rc.cir` plus extra lines before `.end`, written to a scratch file; runs it.
fn rc_with(s: &mut Scratch, lines: &str) -> Run {
    let base = std::fs::read_to_string(data("rc.cir")).expect("rc.cir");
    let text = base.replace(".end", &format!("{lines}\n.end"));
    let path = s.write(&unique("t.cir"), &text);
    cli(&["run", &path])
}

/// Rows of the stderr table: cells of every line with `|`, header removed.
fn rows(err: &str) -> Vec<Vec<String>> {
    err.lines()
        .filter(|l| l.contains(" | "))
        .skip(1)
        .map(|l| l.split('|').map(|c| c.trim().to_owned()).collect())
        .collect()
}

fn row(err: &str, name: &str) -> Vec<String> {
    rows(err)
        .into_iter()
        .find(|r| r[0] == name)
        .unwrap_or_else(|| panic!("no row {name} in {err}"))
}

fn value(err: &str, name: &str) -> f64 {
    row(err, name)[1].parse().expect("number")
}

fn near(v: f64, want: f64, rel: f64) {
    assert!(
        (v - want).abs() <= rel * want.abs(),
        "{v} not within {rel} of {want}"
    );
}

fn expect_error(r: &Run, text: &str) {
    assert_eq!(r.code, 1, "stderr {}", r.err);
    assert!(r.err.contains(text), "missing '{text}' in {}", r.err);
    assert!(r.out.is_empty(), "no simulation expected");
}

#[test]
fn c1_c3_c5_c9_measurements_of_the_rc_step() {
    let r = cli(&["run", &data("rc_meas.cir")]);
    assert_eq!(r.code, 0, "stderr {}", r.err);
    let head: Vec<&str> = r
        .err
        .lines()
        .next()
        .expect("header")
        .split('|')
        .map(str::trim)
        .collect();
    assert_eq!(head, ["name", "value", "unit", "min", "max", "result"]);
    // C1: 19 tau after the step the capacitor is at 5 V.
    near(value(&r.err, "vmax"), 5.0, 0.005);
    assert_eq!(row(&r.err, "vmax")[2..], ["V", "4.9", "5.1", "PASS"]);
    // C3: one tau after the step: 5 (1 - 1/e).
    near(value(&r.err, "v2m"), 5.0 * (1.0 - (-1.0f64).exp()), 0.005);
    assert_eq!(row(&r.err, "v2m")[2..], ["V", "-", "-", "-"]);
    // C5: 10 % to 90 % rise time ln(9) tau.
    near(value(&r.err, "rise"), 9f64.ln() * 1e-3, 0.01);
    assert_eq!(row(&r.err, "rise")[2], "s");
    // Mean resistor current: 5 uC through R1 in 20 ms.
    near(value(&r.err, "iavg"), 5e-6 / 20e-3, 0.01);
    assert_eq!(row(&r.err, "iavg")[2], "A");
    assert!(!r.err.contains("E1001"));
}

#[test]
fn c2_unknown_signal_is_e1000_before_the_run() {
    let mut s = Scratch::new();
    let r = rc_with(&mut s, ".meas tran vmax max v(nope)");
    expect_error(&r, "error E1000: .meas vmax: unknown signal 'v(nope)'");
    let r = rc_with(&mut s, ".meas tran ic max i(c1)");
    expect_error(&r, "error E1000: .meas ic: unknown signal 'i(c1)'");
}

#[test]
fn c4_find_after_the_end_is_an_empty_window() {
    let mut s = Scratch::new();
    let r = rc_with(&mut s, ".meas tran f find v(out) at=50m");
    expect_error(&r, "error E1002: .meas f: empty window (line 6)");
    let r = rc_with(&mut s, ".meas tran a max v(out) from=5m to=2m");
    expect_error(&r, "error E1002: .meas a: empty window");
    let r = rc_with(&mut s, ".meas tran a max v(out) to=30m");
    expect_error(&r, "error E1002: .meas a: empty window");
}

#[test]
fn c6_target_never_reached_with_check_fails() {
    let mut s = Scratch::new();
    let r = rc_with(
        &mut s,
        ".meas tran t trig v(out) val=0.5 rise=1 targ v(out) val=6 rise=1\n.check t max=1",
    );
    assert_eq!(r.code, 3, "stderr {}", r.err);
    assert_eq!(row(&r.err, "t")[1..], ["undefined", "s", "-", "1", "FAIL"]);
    assert_eq!(
        r.err.lines().last(),
        Some("error E1001: 1 of 1 checks failed")
    );
}

#[test]
fn c7_duty_of_a_quarter_square_wave() {
    let r = cli(&["run", &data("duty.cir")]);
    assert_eq!(r.code, 0, "stderr {}", r.err);
    let d = value(&r.err, "d");
    assert!((d - 25.0).abs() <= 0.5, "{d}");
    assert_eq!(row(&r.err, "d")[2], "%");
}

#[test]
fn c8_duty_of_dc_is_undefined_with_a_warning() {
    let r = cli(&["run", &data("dc_duty.cir")]);
    assert_eq!(r.code, 0, "stderr {}", r.err);
    assert_eq!(row(&r.err, "d")[1..], ["undefined", "%", "-", "-", "-"]);
    assert!(
        r.err
            .lines()
            .any(|l| l.starts_with("warning: .meas d:") && l.contains("not reached")),
        "{}",
        r.err
    );
}

#[test]
fn c10_failed_check_exits_3_with_e1001_last() {
    let mut s = Scratch::new();
    let r = rc_with(&mut s, ".meas tran vmax max v(out)\n.check vmax max=4");
    assert_eq!(r.code, 3);
    assert_eq!(row(&r.err, "vmax")[3..], ["-", "4", "FAIL"]);
    assert_eq!(
        r.err.lines().last(),
        Some("error E1001: 1 of 1 checks failed")
    );
    // Bounds are inclusive: min equal to the value passes.
    let r = rc_with(
        &mut s,
        ".meas tran z find v(out) at=0\n.check z min=0 max=0",
    );
    assert_eq!(r.code, 0, "stderr {}", r.err);
    assert_eq!(row(&r.err, "z")[5], "PASS");
}

#[test]
fn c11_check_needs_a_limit() {
    let mut s = Scratch::new();
    let r = rc_with(&mut s, ".meas tran vmax max v(out)\n.check vmax");
    expect_error(
        &r,
        "error E1002: .check vmax: needs min=<v> or max=<v> (line 7)",
    );
    let r = rc_with(
        &mut s,
        ".meas tran vmax max v(out)\n.check vmax min=2 max=1",
    );
    expect_error(&r, "error E1002: .check vmax: min above max");
}

#[test]
fn c12_check_of_an_unknown_measurement() {
    let mut s = Scratch::new();
    let r = rc_with(&mut s, ".meas tran vmax max v(out)\n.check foo max=1");
    expect_error(&r, "error E1004: .check 'foo': no such .meas");
}

#[test]
fn c13_duplicate_measurement_names_both_lines() {
    let mut s = Scratch::new();
    let r = rc_with(
        &mut s,
        ".meas tran vmax max v(out)\n.meas tran vmax min v(out)",
    );
    expect_error(&r, "error E1003: .meas 'vmax' defined twice (lines 6, 7)");
}

#[test]
fn syntax_errors_are_e1002() {
    let mut s = Scratch::new();
    for (line, reason) in [
        (".meas ac a max v(out)", "only '.meas tran' is supported"),
        (".meas tran a bogus v(out)", "unknown function 'bogus'"),
        (".meas tran a max v(out", "expected v(<net>)"),
        (".meas tran a max v(out) at=1m", "unexpected 'at='"),
        (
            ".meas tran a trig v(out) val=1 targ v(out) val=2 rise=1",
            "trig needs val=",
        ),
        (
            ".meas tran a trig v(out) val=1 rise=0 targ v(out) val=2 rise=1",
            "whole number",
        ),
        (".meas tran a max v(out) extra", "unexpected 'extra'"),
        (".meas tran a find v(out)", "find needs at="),
    ] {
        let r = rc_with(&mut s, line);
        expect_error(&r, "error E1002: .meas a");
        assert!(r.err.contains(reason), "{line}: {}", r.err);
    }
}

#[test]
fn c14_c18_csv_is_unchanged_by_meas_and_check() {
    let mut s = Scratch::new();
    let plain = s.path(&unique("plain.csv"));
    let r = cli(&["run", "-o", &plain.to_string_lossy(), &data("rc.cir")]);
    assert_eq!(r.code, 0);
    assert!(r.err.is_empty(), "no table without .meas: {}", r.err);
    let with = s.path(&unique("with.csv"));
    let r = cli(&["run", "-o", &with.to_string_lossy(), &data("rc_meas.cir")]);
    assert_eq!(r.code, 0);
    let failing = s.path(&unique("failing.csv"));
    let base = std::fs::read_to_string(data("rc.cir")).expect("rc.cir");
    let net = s.write(
        &unique("f.cir"),
        &base.replace(
            ".end",
            ".meas tran vmax max v(out)\n.check vmax max=4\n.end",
        ),
    );
    let r = cli(&["run", "-o", &failing.to_string_lossy(), &net]);
    assert_eq!(r.code, 3);
    let read = |p: &Path| std::fs::read(p).expect("csv");
    assert_eq!(read(&plain), read(&with), "C14");
    assert_eq!(read(&plain), read(&failing), "C18");
    // Standard output too.
    assert_eq!(
        cli(&["run", &data("rc.cir")]).out,
        cli(&["run", &data("rc_meas.cir")]).out
    );
}

#[test]
fn c15_help_names_meas_check_and_exit_code_3() {
    let r = cli(&["--help"]);
    for need in [
        ".meas",
        ".check",
        "exit code 3",
        "3 at least one .check failed",
    ] {
        assert!(r.out.contains(need), "missing {need}");
    }
}

#[test]
fn c17_unreached_trigger_without_check_is_a_warning() {
    let mut s = Scratch::new();
    let r = rc_with(
        &mut s,
        ".meas tran t trig v(out) val=9 rise=1 targ v(out) val=4.5 rise=1",
    );
    assert_eq!(r.code, 0, "stderr {}", r.err);
    assert_eq!(row(&r.err, "t")[1..], ["undefined", "s", "-", "-", "-"]);
    assert!(
        r.err.contains("warning: .meas t: trig not reached"),
        "{}",
        r.err
    );
    assert!(!r.err.contains("FAIL"));
}

#[test]
fn simulation_error_prints_no_table() {
    let mut s = Scratch::new();
    let net = s.write(
        &unique("bad.cir"),
        "t\nV1 a 0 DC 1\nR1 a b 1k\nC1 b 0 1u\n.tran 10u 1m\n.meas tran x max v(c)\n.end\n",
    );
    let r = cli(&["run", &net]);
    assert_eq!(r.code, 1);
    assert!(!r.err.contains(" | "), "{}", r.err);
}

/// Relative links of a markdown text that do not exist next to `base`.
fn broken_links(text: &str, base: &Path) -> Vec<String> {
    let mut out = Vec::new();
    for (p, _) in text.match_indices("](") {
        let rest = &text[p + 2..];
        let Some(end) = rest.find(')') else { continue };
        let target = rest[..end].split('#').next().unwrap_or("");
        if target.is_empty() || target.contains("://") {
            continue;
        }
        if !base.join(target).exists() {
            out.push(target.to_owned());
        }
    }
    out
}

#[test]
fn c19_c20_measurements_doc_links_and_codes() {
    let doc = std::fs::read_to_string(DOC).expect("docs/api/measurements.md");
    let base = Path::new(DOC).parent().expect("docs/api");
    assert_eq!(broken_links(&doc, base), Vec::<String>::new(), "C19");
    for need in [
        "| E1000 |",
        "| E1001 |",
        "| E1002 |",
        "| E1003 |",
        "| E1004 |",
        "`max`",
        "`min`",
        "`avg`",
        "`rms`",
        "`pp`",
        "`integ`",
        "`find`",
        "`trig`",
        "`duty`",
        "| 3 |",
    ] {
        assert!(doc.contains(need), "missing {need}");
    }
    // C20: a broken link in a copy is found and named.
    let mut s = Scratch::new();
    let copy = s.write(
        &unique("measurements.md"),
        &format!("{doc}\nSee [x](nope/missing.md).\n"),
    );
    let copy = Path::new(&copy);
    let text = std::fs::read_to_string(copy).expect("copy");
    assert_eq!(broken_links(&text, base), ["nope/missing.md"]);
}

// Cleanup 084: requirements that had no CLI test yet (behaviour unchanged).

#[test]
fn failed_simulation_prints_no_table() {
    // Two voltage sources in parallel: the run fails (singular matrix), not the import.
    let mut s = Scratch::new();
    let net = s.write(
        &unique("par.cir"),
        "t\nV1 a 0 DC 1\nV2 a 0 DC 2\nR1 a 0 1k\n.tran 10u 1m\n.meas tran x max v(a)\n.check x max=5\n.end\n",
    );
    let r = cli(&["run", &net]);
    assert_eq!(r.code, 1, "stderr {}", r.err);
    assert!(r.err.contains("simulation failed"), "{}", r.err);
    assert!(
        !r.err.contains(" | ") && !r.err.contains("E1001"),
        "{}",
        r.err
    );
}

#[test]
fn differential_voltage_source_current_and_alias() {
    let mut s = Scratch::new();
    let r = rc_with(
        &mut s,
        ".MEASURE TRAN Vr MAX V(in,out)\n.meas tran isrc min i(v1)\n.meas tran q integ i(r1)\n.meas tran vs integ v(out) from=10m to=20m",
    );
    assert_eq!(r.code, 0, "stderr {}", r.err);
    // At the step the whole 5 V lies across R1.
    near(value(&r.err, "vr"), 5.0, 0.01);
    assert_eq!(row(&r.err, "vr")[2], "V");
    // The source delivers 5 mA at the step; ngspice sign: negative into the + node.
    near(value(&r.err, "isrc"), -5e-3, 0.01);
    assert_eq!(row(&r.err, "isrc")[2], "A");
    // Charge into C1: 5 uC.
    near(value(&r.err, "q"), 5e-6, 0.01);
    assert_eq!(row(&r.err, "q")[2], "A*s");
    // 10 ms at (nearly) 5 V.
    near(value(&r.err, "vs"), 0.05, 0.005);
    assert_eq!(row(&r.err, "vs")[2], "V*s");
}

#[test]
fn rms_pp_min_and_fall_cross_edges() {
    let mut s = Scratch::new();
    let net = s.write(
        &unique("sq.cir"),
        "t\nV1 a 0 pulse(0 5 0 1n 1n 250u 1m)\nR1 a 0 1k\n.tran 1u 10m\n\
         .meas tran r rms v(a)\n.meas tran p pp v(a)\n.meas tran lo min v(a)\n\
         .meas tran per trig v(a) val=2.5 fall=1 targ v(a) val=2.5 fall=2\n\
         .meas tran half trig v(a) val=2.5 cross=1 targ v(a) val=2.5 cross=2\n.end\n",
    );
    let r = cli(&["run", &net]);
    assert_eq!(r.code, 0, "stderr {}", r.err);
    // 25 % at 5 V: rms 5 * sqrt(0.25) = 2.5 V.
    near(value(&r.err, "r"), 2.5, 0.01);
    near(value(&r.err, "p"), 5.0, 0.001);
    assert!(value(&r.err, "lo").abs() < 1e-9);
    // Period from fall to fall, high time from rise to fall.
    near(value(&r.err, "per"), 1e-3, 0.001);
    near(value(&r.err, "half"), 250e-6, 0.001);
}

#[test]
fn check_twice_and_window_before_start_are_e1002() {
    let mut s = Scratch::new();
    let r = rc_with(
        &mut s,
        ".meas tran vmax max v(out)\n.check vmax max=6\n.check vmax min=1",
    );
    expect_error(&r, "error E1002: .check vmax: checked twice (lines 7, 8)");
    let net = s.write(
        &unique("start.cir"),
        "t\nV1 a 0 DC 1\nR1 a 0 1k\n.tran 10u 5m 1m\n.meas tran a max v(a) from=0.5m\n.end\n",
    );
    expect_error(&cli(&["run", &net]), "error E1002: .meas a: empty window");
}

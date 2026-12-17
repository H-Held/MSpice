// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! `lohuwika run --timing`: phase times and peak memory as one JSON line on standard error.

mod support;

use serde_json::Value;
use support::{cli, fixture, CLI_FIXTURES};

#[test]
fn timing_is_one_json_line_and_leaves_the_csv_unchanged() {
    let netlist = fixture(CLI_FIXTURES, "rc_ok.cir");
    let plain = cli(&["run", &netlist]);
    let timed = cli(&["run", "--timing", &netlist]);
    assert_eq!((plain.code, timed.code), (0, 0), "{}", timed.err);
    assert_eq!(plain.out, timed.out);
    assert!(
        plain.err.is_empty(),
        "no timing unless asked: {}",
        plain.err
    );
    assert_eq!(timed.err.lines().count(), 1, "{}", timed.err);
    let v: Value = serde_json::from_str(&timed.err).expect("JSON");
    let s = |key: &str| v[key].as_f64().unwrap_or_else(|| panic!("{key} in {v}"));
    let compute = s("parse_s") + s("plan_s") + s("solve_s");
    assert!((s("compute_s") - compute).abs() < 1e-9, "{v}");
    assert!(s("solve_s") > 0.0 && s("output_s") > 0.0, "{v}");
    assert!(
        s("read_s") + s("compute_s") + s("output_s") <= s("total_s"),
        "{v}"
    );
    assert_eq!(v["samples"], plain.out.lines().count() - 1);
    assert_eq!(v["unknowns"], 2);
    if cfg!(any(windows, target_os = "linux")) {
        assert!(v["peak_rss_bytes"].as_u64() > Some(1 << 20), "{v}");
    }
}

#[test]
fn timing_takes_no_value_and_a_failed_run_keeps_its_error() {
    let r = cli(&["run", "--timing=json", "x.cir"]);
    assert_eq!(r.code, 2);
    assert_eq!(
        r.err,
        "lohuwika: error: unknown option '--timing=json'\nRun 'lohuwika --help' for usage.\n"
    );
    let r = cli(&["run", "--timing", "missing.cir"]);
    assert_eq!(r.code, 1);
    assert!(
        r.err
            .starts_with("lohuwika: error: cannot read 'missing.cir'\n{"),
        "{}",
        r.err
    );
    assert!(r.out.is_empty());
}

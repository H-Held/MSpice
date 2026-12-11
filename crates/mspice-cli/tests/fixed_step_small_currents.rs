// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors
//! MSpice#119: with `--fixed-step`, a jump (B source of time, switch) into an unresolved
//! LC (20 nH, 5 pF: 500 MHz) rang on in the trapezoid rule; a current mirror rectified the
//! ringing: small currents 1.5 to 16 times too large. Reference: analytic series-RLC
//! response (netlist comments); the fixed-step values must match within 2 %. A jump made
//! by a switch is not covered yet (open decision).

mod support;

use support::{cli, fixture, CLI_FIXTURES};

/// Measurement `name` from the table on standard error.
fn meas(err: &str, name: &str) -> f64 {
    err.lines()
        .find_map(|l| {
            let cells: Vec<&str> = l.split('|').map(str::trim).collect();
            (cells.first() == Some(&name)).then(|| cells[1].parse().expect("number"))
        })
        .unwrap_or_else(|| panic!("no {name} in {err}"))
}

fn run(netlist: &str, fixed: bool) -> String {
    let path = fixture(CLI_FIXTURES, netlist);
    let mut args = vec!["run", path.as_str()];
    if fixed {
        args.insert(1, "--fixed-step");
    }
    let r = cli(&args);
    assert_eq!(r.code, 0, "{netlist}: stderr {}", r.err);
    r.err
}

fn within(value: f64, reference: f64, rel: f64, what: &str) {
    assert!(
        (value - reference).abs() <= rel * reference.abs(),
        "{what}: {value}, reference {reference}"
    );
}

/// 3 to 10 s each in a release build (0.1 ms of 10 ns steps plus settling).
mod speed_medium {
    use super::*;

    #[test]
    fn b_source_jump_small_currents_match_the_analytic_values() {
        for fixed in [true, false] {
            let err = run("small_current_b_jump.cir", fixed);
            let tag = if fixed { "fixed" } else { "adaptive" };
            // i+ avg: 84.89 uA ringing + 1.2 uA through Rl; before the fix 1336 uA.
            within(meas(&err, "ipos_avg"), 86.09e-6, 0.02, tag);
            // Before the fix 2.92 mA.
            within(meas(&err, "iout_rms"), 5.029e-3, 0.02, tag);
            within(meas(&err, "iout_max"), 0.3591, 0.02, tag);
            within(meas(&err, "out_avg"), 12.0, 0.003, tag);
        }
    }

    #[test]
    fn switch_jump_is_not_settled_yet() {
        // Open decision 2026-12-11-119-switch-settling: settling after switch events would
        // change the sample count of 4 golden cases. Until then the fixed step keeps the old
        // result for a jump made by a switch (7.31 mA, not asserted); adaptive matches the
        // analytic value, the large signal matches in both modes.
        let err = run("small_current_switch.cir", false);
        within(meas(&err, "iout_rms"), 4.922e-3, 0.02, "switch adaptive");
        let err = run("small_current_switch.cir", true);
        within(meas(&err, "out_avg"), 12.0, 0.003, "switch fixed");
    }

    #[test]
    fn twenty_ns_edges_small_currents_match_the_reference() {
        for fixed in [true, false] {
            let err = run("small_current_ramp.cir", fixed);
            // RK4 reference with 0.1 ps steps; before the fix 89.9 uA and 0.332 mA.
            within(meas(&err, "ipos_avg"), 7.23e-6, 0.02, "ramp");
            within(meas(&err, "iout_rms"), 0.2625e-3, 0.02, "ramp");
        }
    }
}

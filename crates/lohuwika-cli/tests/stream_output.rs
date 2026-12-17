// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! `lohuwika run -o <file>` writes during the run; `--threads` never changes the output.

mod support;

use std::fs;

use support::{cli, fixture, unique_temp_dir, CLI_FIXTURES};

/// Enough rows for several blocks of the writer.
const RC: &str = "* rc\nV1 in 0 SIN(0 1 1k)\nR1 in out 1k\nC1 out 0 1u\n.tran 1u 20m\n.end\n";
/// Starts, then fails: the step limit is reached.
const LIMIT: &str = "5000";

#[test]
fn file_equals_standard_output_for_every_thread_count() {
    let dir = unique_temp_dir("lohuwika-stream");
    fs::create_dir_all(&dir).expect("folder");
    let net = dir.join("rc.cir").to_string_lossy().into_owned();
    let out = dir.join("out.csv").to_string_lossy().into_owned();
    fs::write(&net, RC).expect("netlist");
    let want = cli(&["run", &net]);
    assert_eq!(want.code, 0, "{}", want.err);
    for threads in ["1", "2", "4", "1000", "auto"] {
        let r = cli(&["run", "--threads", threads, "-o", &out, &net]);
        assert_eq!((r.code, r.out.as_str(), r.err.as_str()), (0, "", ""));
        let got = fs::read_to_string(&out).expect("output");
        assert!(got == want.out, "threads {threads}");
    }
    assert_eq!(
        fs::read_dir(&dir).expect("folder").count(),
        2,
        "no part file"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn failed_run_keeps_the_old_output_and_leaves_no_part_file() {
    let dir = unique_temp_dir("lohuwika-stream");
    fs::create_dir_all(&dir).expect("folder");
    let net = dir.join("rc.cir").to_string_lossy().into_owned();
    let out = dir.join("out.csv").to_string_lossy().into_owned();
    fs::write(&net, RC).expect("netlist");
    fs::write(&out, "old").expect("old output");
    let r = cli(&["run", "--max-steps", LIMIT, "-o", &out, &net]);
    assert_eq!(r.code, 1);
    assert!(
        r.err.starts_with(&format!(
            "{net}: error: simulation failed: maximum step count {LIMIT} exceeded at t = "
        )),
        "{}",
        r.err
    );
    assert_eq!(fs::read_to_string(&out).expect("output"), "old");
    assert_eq!(
        fs::read_dir(&dir).expect("folder").count(),
        2,
        "no part file"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn bad_thread_counts_are_usage_errors() {
    let net = fixture(CLI_FIXTURES, "rc_ok.cir");
    for bad in ["0", "-1", "abc", ""] {
        let r = cli(&["run", "--threads", bad, &net]);
        assert_eq!(r.code, 2, "{bad}");
        assert_eq!(
            r.err,
            "lohuwika: error: option --threads needs a positive integer or 'auto'\n\
             Run 'lohuwika --help' for usage.\n"
        );
        assert!(r.out.is_empty());
    }
    assert_eq!(cli(&["run", "--threads"]).code, 2);
}

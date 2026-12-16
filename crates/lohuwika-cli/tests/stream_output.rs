// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Output files of `lohuwika run` and `lohuwika convert`; `--threads` never changes them.

mod support;

use std::fs;

use support::{cli, fixture, unique_temp_dir, CLI_FIXTURES};

/// Enough rows for several pieces of the writer.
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

/// Folder with the netlist; the paths of the netlist and of two files in the folder.
fn folder() -> (std::path::PathBuf, [String; 3]) {
    let dir = unique_temp_dir("lohuwika-table");
    fs::create_dir_all(&dir).expect("folder");
    let path = |f: &str| dir.join(f).to_string_lossy().into_owned();
    let files = [path("rc.cir"), path("rc.bin"), path("rc.csv")];
    fs::write(&files[0], RC).expect("netlist");
    (dir, files)
}

#[test]
fn converted_binary_file_equals_the_csv_of_the_run() {
    let (dir, [net, bin, csv]) = folder();
    let want = cli(&["run", &net]);
    assert_eq!(want.code, 0, "{}", want.err);
    let r = cli(&["run", "--format", "bin", "-o", &bin, &net]);
    assert_eq!((r.code, r.out.as_str(), r.err.as_str()), (0, "", ""));
    for threads in ["1", "3", "auto"] {
        let r = cli(&["convert", "--threads", threads, &bin, "-o", &csv]);
        assert_eq!((r.code, r.out.as_str(), r.err.as_str()), (0, "", ""));
        let got = fs::read_to_string(&csv).expect("CSV");
        assert!(got == want.out, "threads {threads}");
    }
    let r = cli(&["convert", &bin]);
    assert_eq!((r.code, r.err.as_str()), (0, ""));
    assert!(r.out == want.out);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn damaged_table_keeps_the_old_csv() {
    let (dir, [net, bin, csv]) = folder();
    assert_eq!(cli(&["run", "--format", "bin", "-o", &bin, &net]).code, 0);
    let whole = fs::read(&bin).expect("table");
    fs::write(&bin, &whole[..whole.len() - 1]).expect("table");
    fs::write(&csv, "old").expect("old CSV");
    for (input, message) in [
        (&bin, "table file is damaged or incomplete"),
        (&net, "not a LoHuWiKa table file"),
    ] {
        let r = cli(&["convert", input, "-o", &csv]);
        assert_eq!((r.code, r.out.as_str()), (1, ""));
        assert_eq!(r.err, format!("{input}: error: {message}\n"));
        assert_eq!(fs::read_to_string(&csv).expect("CSV"), "old");
    }
    // The table itself as output: refused, not emptied.
    fs::write(&bin, &whole).expect("table");
    let r = cli(&["convert", &bin, "-o", &bin]);
    assert_eq!(
        (r.code, r.err.lines().next()),
        (
            2,
            Some("lohuwika: error: the CSV file must not be the table file")
        )
    );
    assert!(fs::read(&bin).expect("table") == whole);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn wrong_convert_and_format_options_are_usage_errors() {
    let net = fixture(CLI_FIXTURES, "rc_ok.cir");
    let usage = |args: &[&str]| {
        let r = cli(args);
        assert_eq!((r.code, r.out.as_str()), (2, ""), "{args:?}");
        r.err.lines().next().unwrap_or_default().to_owned()
    };
    assert_eq!(
        usage(&["convert"]),
        "lohuwika: error: convert needs a table file"
    );
    assert_eq!(
        usage(&["convert", "a.bin", "b.bin"]),
        "lohuwika: error: more than one table file given"
    );
    assert_eq!(
        usage(&["convert", "--fast", "a.bin"]),
        "lohuwika: error: unknown option '--fast'"
    );
    assert_eq!(
        usage(&["run", "--format", "xml", &net]),
        "lohuwika: error: option --format needs csv or bin"
    );
}

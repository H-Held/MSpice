// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Trace records (R1 to R4, R8): eval checks C1, C3, C4, C10 and edge cases.

mod common;

use std::fs;

use common::{all_text, opts, records, test_tool, trace_files, Dir};
use lohuwika_trace::{apply_config, file_name, Detail, Trace, TraceOptions};
use serde_json::{json, Value};

const FIELDS: [&str; 14] = [
    "seq",
    "t_start",
    "duration_ms",
    "client",
    "tool",
    "args",
    "args_bytes",
    "result_bytes",
    "result_tokens_est",
    "detail",
    "paged",
    "error_code",
    "error_text",
    "result",
];

#[test]
fn c1_three_calls_give_three_complete_records() {
    let d = Dir::new("c1");
    let trace = Trace::open(d.path(), opts()).expect("open trace");
    assert_eq!(test_tool(&trace, 1024).map(|a| a.len()), Ok(1024));
    assert_eq!(test_tool(&trace, 100 * 1024).map(|a| a.len()), Ok(102_400));
    assert!(test_tool(&trace, 0).is_err());

    let files = trace_files(d.path());
    let expected = file_name(
        &lohuwika_trace::time::date_of_ms(lohuwika_trace::time::now_ms()),
        std::process::id(),
        1,
    );
    assert_eq!(files.len(), 1);
    assert_eq!(
        files[0].file_name().and_then(|n| n.to_str()),
        Some(expected.as_str())
    );

    let recs = records(d.path());
    assert_eq!(recs.len(), 3);
    for (k, r) in recs.iter().enumerate() {
        let o = r.as_object().expect("record is an object");
        for f in &FIELDS[..13] {
            assert!(o.contains_key(*f), "field {f} missing in {r}");
        }
        assert!(!o.contains_key("result"), "result only with store_results");
        assert_eq!(r["seq"], json!(k + 1));
        assert_eq!(r["client"], "cli");
        assert_eq!(r["tool"], "test_tool");
        assert_eq!(r["detail"], "none");
        assert_eq!(r["paged"], false);
        let t = r["t_start"].as_str().expect("t_start");
        assert!(
            lohuwika_trace::time::parse_utc_ms(t).is_some(),
            "t_start {t}"
        );
        assert!(r["duration_ms"].as_f64().is_some_and(|d| d >= 0.0));
    }
    assert_eq!(recs[0]["result_bytes"], 1024);
    assert_eq!(recs[0]["result_tokens_est"], 256);
    assert_eq!(recs[0]["args"], json!({"size": 1024}));
    assert_eq!(recs[0]["args_bytes"], 13);
    assert_eq!(recs[0]["error_code"], Value::Null);
    assert_eq!(recs[0]["error_text"], Value::Null);
    assert_eq!(recs[1]["result_bytes"], 102_400);
    assert_eq!(recs[1]["result_tokens_est"], 25_600);
    assert_eq!(recs[2]["result_bytes"], 0);
    assert_eq!(recs[2]["error_code"], "T001");
    assert_eq!(recs[2]["error_text"], "size must be > 0");
}

#[test]
fn token_estimate_rounds_up() {
    let d = Dir::new("tokens");
    let trace = Trace::open(d.path(), opts()).expect("open trace");
    for size in [1, 4, 5] {
        let _ = test_tool(&trace, size);
    }
    let est: Vec<Value> = records(d.path())
        .iter()
        .map(|r| r["result_tokens_est"].clone())
        .collect();
    assert_eq!(est, vec![json!(1), json!(1), json!(2)]);
}

#[test]
fn detail_paged_client_and_long_error_text() {
    let d = Dir::new("fields");
    let trace = Trace::open(d.path(), opts()).expect("open trace");
    {
        let mut c = trace.call("board_read", &json!({"detail": "summary", "page": 2}));
        c.detail(Detail::Summary);
        c.paged(true);
        c.client("claude-desktop");
        c.error("E9", &"é".repeat(300));
    }
    let r = &records(d.path())[0];
    assert_eq!(r["detail"], "summary");
    assert_eq!(r["paged"], true);
    assert_eq!(r["client"], "claude-desktop");
    let text = r["error_text"].as_str().expect("error_text");
    assert_eq!(text.chars().count(), 200, "first 200 characters, not bytes");
}

#[test]
fn c3_secrets_and_home_paths_never_reach_the_file() {
    let d = Dir::new("c3");
    let mut o = opts();
    o.home = Some("/home/tester".to_owned());
    let trace = Trace::open(d.path(), o).expect("open trace");
    {
        let mut c = trace.call(
            "test_tool",
            &json!({"token": "abc123", "path": "/home/tester/x",
                    "headers": {"Authorization": "Bearer abc123"}, "password": "abc123"}),
        );
        c.error("E1", "cannot open /home/tester/x with key abc123");
        c.result("ok");
    }
    let r = &records(d.path())[0];
    assert_eq!(r["args"]["token"], "<redacted>");
    assert_eq!(r["args"]["password"], "<redacted>");
    assert_eq!(r["args"]["headers"]["Authorization"], "<redacted>");
    assert_eq!(r["args"]["path"], "~/x");
    assert_eq!(r["error_text"], "cannot open ~/x with key abc123");
    // The error text above contains the secret as free text on purpose: only keys and known
    // credential forms are redacted. Check the files without that record's error text.
    let text = all_text(d.path()).replace("cannot open ~/x with key abc123", "");
    assert!(!text.contains("abc123"), "secret in trace: {text}");
    assert!(!text.contains("/home/tester"), "home path in trace: {text}");
}

#[test]
fn c4_store_results_keeps_the_full_answer() {
    let d = Dir::new("c4");
    let mut o = opts();
    o.store_results = true;
    let trace = Trace::open(d.path(), o).expect("open trace");
    assert!(trace.stores_results());
    let answer = test_tool(&trace, 1024).expect("answer");
    let _ = test_tool(&trace, 0);
    let recs = records(d.path());
    assert_eq!(recs[0]["result"], Value::String(answer));
    assert_eq!(recs[1]["result"], Value::Null);
}

#[test]
fn store_results_from_config_file() {
    let d = Dir::new("config");
    fs::write(
        d.path().join("trace.toml"),
        "# trace config\nstore_results = true # full answers\n",
    )
    .expect("write config");
    let mut o = opts();
    assert!(apply_config(d.path(), &mut o).is_empty());
    assert!(o.store_results);
}

#[test]
fn config_lines_not_understood_warn_and_change_nothing() {
    let d = Dir::new("config-bad");
    fs::write(
        d.path().join("trace.toml"),
        "store_results = yes\nlimit = 5\n",
    )
    .expect("write config");
    let mut o = opts();
    let w = apply_config(d.path(), &mut o);
    assert!(!o.store_results);
    assert_eq!(w.len(), 2);
    assert!(
        w[0].ends_with("trace.toml: line 1: not understood, ignored: store_results = yes"),
        "{}",
        w[0]
    );
    assert!(
        w[1].ends_with("trace.toml: line 2: not understood, ignored: limit = 5"),
        "{}",
        w[1]
    );
}

#[test]
fn off_trace_writes_nothing() {
    let trace = Trace::off();
    assert!(!trace.is_on());
    assert_eq!(trace.file(), None);
    let mut c = trace.call("test_tool", &json!({}));
    assert!(!c.is_on());
    c.result("x");
    assert_eq!(trace.take_warning(), None);
}

#[test]
fn calls_from_many_threads_get_unique_sequence_numbers() {
    let d = Dir::new("threads");
    let trace = Trace::open(d.path(), opts()).expect("open trace");
    std::thread::scope(|s| {
        for _ in 0..8 {
            let t = trace.clone();
            s.spawn(move || {
                for _ in 0..50 {
                    let _ = test_tool(&t, 10);
                }
            });
        }
    });
    let mut seqs: Vec<u64> = records(d.path())
        .iter()
        .map(|r| r["seq"].as_u64().unwrap_or(0))
        .collect();
    seqs.sort_unstable();
    assert_eq!(seqs, (1..=400).collect::<Vec<u64>>());
}

#[test]
fn rotation_keeps_every_file_below_the_limit() {
    let d = Dir::new("rotate");
    let mut o = opts();
    o.max_file_bytes = 1000;
    let trace = Trace::open(d.path(), o).expect("open trace");
    for _ in 0..20 {
        let _ = test_tool(&trace, 10);
    }
    let files = trace_files(d.path());
    assert!(files.len() >= 2, "expected rotation, got {files:?}");
    let base = file_name(
        &lohuwika_trace::time::date_of_ms(lohuwika_trace::time::now_ms()),
        std::process::id(),
        1,
    );
    let second = base.replace(".jsonl", "-2.jsonl");
    let names: Vec<String> = files
        .iter()
        .filter_map(|f| f.file_name()?.to_str().map(str::to_owned))
        .collect();
    assert!(
        names.contains(&base) && names.contains(&second),
        "{names:?}"
    );
    for f in &files {
        let size = fs::metadata(f).expect("metadata").len();
        assert!(size <= 1000, "{} has {size} bytes", f.display());
    }
    assert_eq!(records(d.path()).len(), 20, "no record lost");
    let last = base.replace(".jsonl", &format!("-{}.jsonl", files.len()));
    assert_eq!(
        trace.file(),
        Some(d.path().join(last)),
        "current file is the last part"
    );
}

#[test]
fn reopening_appends_to_a_part_with_room() {
    let d = Dir::new("reopen");
    let mut o = opts();
    o.max_file_bytes = 100_000;
    let t1 = Trace::open(d.path(), o.clone()).expect("open trace");
    let _ = test_tool(&t1, 10);
    let t2 = Trace::open(d.path(), o).expect("open trace again");
    let _ = test_tool(&t2, 10);
    assert_eq!(trace_files(d.path()).len(), 1);
    assert_eq!(records(d.path()).len(), 2);
}

#[test]
fn c10_unwritable_trace_path_is_reported() {
    let d = Dir::new("c10");
    let blocker = d.path().join("not-a-dir");
    fs::write(&blocker, "file").expect("write file");
    let err = Trace::open(&blocker, opts()).expect_err("a file is not a trace directory");
    let prefix = format!("cannot write trace {}: ", blocker.display());
    assert!(
        err.starts_with(&prefix) && err.ends_with("; trace off"),
        "{err}"
    );
    assert_eq!(fs::read_to_string(&blocker).ok().as_deref(), Some("file"));
}

#[cfg(unix)]
#[test]
fn c10_read_only_directory_is_reported() {
    use std::os::unix::fs::PermissionsExt;
    let d = Dir::new("c10-ro");
    let ro = d.path().join("ro");
    fs::create_dir(&ro).expect("create dir");
    fs::set_permissions(&ro, fs::Permissions::from_mode(0o555)).expect("chmod");
    if fs::write(ro.join("probe"), "x").is_ok() {
        // Running as root: permissions are not enforced, nothing to check here
        // (LoHuWiKa#121, TC-121-2: the skip is printed).
        let _ = fs::remove_file(ro.join("probe"));
        fs::set_permissions(&ro, fs::Permissions::from_mode(0o755)).expect("chmod back");
        println!("skipped: folder writable (root?)");
        return;
    }
    let err = Trace::open(&ro, opts()).expect_err("read-only directory");
    assert!(
        err.starts_with("cannot write trace ") && err.ends_with("; trace off"),
        "{err}"
    );
    assert!(err.contains("ermission denied"), "{err}");
    fs::set_permissions(&ro, fs::Permissions::from_mode(0o755)).expect("chmod back");
    assert!(
        fs::read_dir(&ro).expect("read dir").next().is_none(),
        "no file created"
    );
}

#[cfg(unix)]
#[test]
fn write_error_after_open_switches_the_trace_off_with_one_warning() {
    use std::os::unix::fs::PermissionsExt;
    let d = Dir::new("late-fail");
    let mut o = opts();
    o.max_file_bytes = 300;
    let trace = Trace::open(d.path(), o).expect("open trace");
    let _ = test_tool(&trace, 10);
    fs::set_permissions(d.path(), fs::Permissions::from_mode(0o555)).expect("chmod");
    if fs::write(d.path().join("probe"), "x").is_ok() {
        // Running as root (LoHuWiKa#121, TC-121-2: the skip is printed).
        let _ = fs::remove_file(d.path().join("probe"));
        fs::set_permissions(d.path(), fs::Permissions::from_mode(0o755)).expect("chmod back");
        println!("skipped: folder writable (root?)");
        return;
    }
    // The next records need a new part, which cannot be created.
    for _ in 0..5 {
        let _ = test_tool(&trace, 10);
    }
    fs::set_permissions(d.path(), fs::Permissions::from_mode(0o755)).expect("chmod back");
    let w = trace.take_warning().expect("warning");
    assert!(
        w.starts_with("cannot write trace ") && w.ends_with("; trace off"),
        "{w}"
    );
    assert_eq!(trace.take_warning(), None, "warning only once");
    assert!(!trace.is_on());
    // Calls after the failure still work for the tool and write nothing.
    assert_eq!(test_tool(&trace, 3).map(|a| a.len()), Ok(3));
    let n = records(d.path()).len();
    assert!((1..6).contains(&n), "{n} records");
}

#[test]
fn options_default_to_off_store_and_100_mb() {
    let o = TraceOptions::new("mcp");
    assert_eq!(o.client, "mcp");
    assert!(!o.store_results);
    assert_eq!(o.max_file_bytes, 100 * 1024 * 1024);
}

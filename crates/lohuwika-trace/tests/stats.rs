// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Statistics (R5) and comparison (R6): eval checks C6, C7, C8, C11.

mod common;

use std::fs;

use common::{at, c6_fixture, line, sized, Dir};
use lohuwika_trace::stats::{compare, load, percent_text, stats, Presence};
use serde_json::json;

#[test]
fn c6_repeats_error_loops_and_top_10() {
    let d = Dir::new("c6");
    let f = d.path().join("trace-2026-12-09-1.jsonl");
    fs::write(&f, c6_fixture()).expect("write fixture");
    let loaded = load(&f).expect("load");
    assert!(loaded.warnings.is_empty());
    let s = stats(&loaded);
    assert_eq!(s.calls, 22);

    // board_read: 5 calls in 8 s; the call 2 minutes later starts no new repeat. drc: the 3
    // failing calls and the successful 4th have the same args, so they are a repeat as well.
    assert_eq!(s.repeats.len(), 2, "{:?}", s.repeats);
    let r = &s.repeats[0];
    assert_eq!(
        (r.tool.as_str(), r.count, r.first_seq, r.span_ms),
        ("board_read", 5, 13, 8000)
    );
    assert_eq!(r.args, r#"{"board":"a"}"#);
    assert_eq!((s.repeats[1].tool.as_str(), s.repeats[1].count), ("drc", 4));

    assert_eq!(s.error_loops.len(), 1, "{:?}", s.error_loops);
    let l = &s.error_loops[0];
    assert_eq!(
        (l.tool.as_str(), l.error_code.as_str(), l.count, l.first_seq),
        ("drc", "D001", 3, 18)
    );
    assert_eq!(l.error_text, "failed: D001");

    assert_eq!(s.largest.len(), 10);
    let sizes: Vec<u64> = s.largest.iter().map(|e| e.result_bytes).collect();
    assert_eq!(
        sizes,
        vec![50_000, 50_000, 50_000, 50_000, 50_000, 50_000, 12_000, 11_000, 10_000, 9_000]
    );

    let board = s
        .tools
        .iter()
        .find(|t| t.tool == "board_read")
        .expect("board_read");
    assert_eq!(
        (
            board.calls,
            board.total_bytes,
            board.max_bytes,
            board.tokens_est
        ),
        (6, 300_000, 50_000, 75_000)
    );
    assert_eq!(s.tools[0].tool, "board_read", "sorted by total bytes");
    let drc = s.tools.iter().find(|t| t.tool == "drc").expect("drc");
    assert_eq!((drc.calls, drc.errors, drc.median_ms), (4, 3, 19.5));

    let text = s.to_text(&loaded);
    assert!(
        text.contains("board_read x5 within 8 s from seq 13"),
        "{text}"
    );
    assert!(
        text.contains("drc D001 x3 from seq 18: failed: D001"),
        "{text}"
    );
    let j = s.to_json(&loaded);
    assert_eq!(j["repeats"][0]["count"], 5);
    assert_eq!(j["error_loops"][0]["count"], 3);
}

#[test]
fn c6_no_repeat_or_loop_where_there_is_none() {
    // Negative: calls 61 s apart, different args, errors interrupted by a success.
    let d = Dir::new("c6-neg");
    let f = d.path().join("t.jsonl");
    let lines = [
        line(1, &at(0), "a", json!({"x": 1}), 5, None),
        line(2, &at(61), "a", json!({"x": 1}), 5, None),
        line(3, &at(62), "a", json!({"x": 2}), 5, None),
        line(4, &at(70), "b", json!({}), 0, Some("E1")),
        line(5, &at(71), "b", json!({}), 0, Some("E1")),
        line(6, &at(72), "b", json!({}), 3, None),
        line(7, &at(73), "b", json!({}), 0, Some("E1")),
        line(8, &at(74), "c", json!({}), 0, Some("E1")),
    ];
    fs::write(&f, lines.join("\n")).expect("write");
    let s = stats(&load(&f).expect("load"));
    // b with args {} at 70, 71, 72, 73 s: that is a repeat of 4.
    assert_eq!(s.repeats.len(), 1, "{:?}", s.repeats);
    assert_eq!((s.repeats[0].tool.as_str(), s.repeats[0].count), ("b", 4));
    assert!(s.error_loops.is_empty(), "{:?}", s.error_loops);
}

#[test]
fn c7_compare_reports_growth_per_tool() {
    let old = Dir::new("c7-old");
    let new = Dir::new("c7-new");
    fs::write(
        old.path().join("t.jsonl"),
        sized(&[("A", 1000, 4), ("B", 200, 2), ("gone_tool", 5, 1)]),
    )
    .expect("write");
    fs::write(
        new.path().join("t.jsonl"),
        sized(&[("A", 1500, 4), ("B", 100, 2), ("new_tool", 5, 1)]),
    )
    .expect("write");
    let changes = compare(
        &load(old.path()).expect("old"),
        &load(new.path()).expect("new"),
    );
    let a = changes.iter().find(|c| c.tool == "A").expect("A");
    assert_eq!((a.old_total, a.new_total), (4000, 6000));
    assert_eq!(percent_text(a.total_pct()), "+50 %");
    assert_eq!(percent_text(a.median_pct()), "+50 %");
    assert!(a.grew_above(20.0));
    assert!(!a.grew_above(50.0), "exactly +50 % is not more than 50 %");
    let b = changes.iter().find(|c| c.tool == "B").expect("B");
    assert_eq!(percent_text(b.total_pct()), "-50 %");
    assert!(!b.grew_above(0.0));
    let presence: Vec<(&str, Presence)> = changes
        .iter()
        .map(|c| (c.tool.as_str(), c.presence))
        .collect();
    assert_eq!(
        presence,
        vec![
            ("A", Presence::Both),
            ("B", Presence::Both),
            ("gone_tool", Presence::Gone),
            ("new_tool", Presence::New)
        ]
    );
    assert!(changes
        .iter()
        .filter(|c| c.presence != Presence::Both)
        .all(|c| !c.grew_above(0.0)));
}

#[test]
fn c11_corrupt_lines_are_skipped_and_named() {
    let d = Dir::new("c11");
    let f = d.path().join("t.jsonl");
    let text = [
        line(1, &at(0), "a", json!({}), 10, None),
        "{not json".to_owned(),
        line(2, &at(1), "a", json!({}), 30, None),
        r#"{"seq":3,"tool":"a"}"#.to_owned(),
    ]
    .join("\n");
    fs::write(&f, text).expect("write");
    let loaded = load(&f).expect("load");
    assert_eq!(
        loaded.warnings,
        vec![
            format!("skipped corrupt line 2 in {}", f.display()),
            format!("skipped corrupt line 4 in {}", f.display()),
        ]
    );
    let s = stats(&loaded);
    assert_eq!((s.calls, s.tools[0].total_bytes), (2, 40));
}

#[test]
fn load_errors_name_the_path() {
    let d = Dir::new("load-err");
    let missing = d.path().join("missing.jsonl");
    let e = load(&missing).expect_err("missing file");
    assert!(
        e.starts_with(&format!("cannot read '{}': ", missing.display())),
        "{e}"
    );
    let e = load(d.path()).expect_err("empty dir");
    assert_eq!(
        e,
        format!("no trace files (*.jsonl) in '{}'", d.path().display())
    );
}

#[test]
fn a_directory_loads_all_jsonl_files_in_time_order() {
    let d = Dir::new("dir");
    fs::write(
        d.path().join("b.jsonl"),
        line(1, &at(5), "x", json!({}), 1, None),
    )
    .expect("write");
    fs::write(
        d.path().join("a.jsonl"),
        line(1, &at(9), "y", json!({}), 2, None),
    )
    .expect("write");
    fs::write(d.path().join("notes.txt"), "ignored").expect("write");
    let loaded = load(d.path()).expect("load");
    assert_eq!(loaded.files.len(), 2);
    let tools: Vec<&str> = loaded.entries.iter().map(|e| e.tool.as_str()).collect();
    assert_eq!(tools, vec!["x", "y"]);
}

#[test]
fn calls_exactly_60_s_apart_still_repeat() {
    // Cleanup 084: the 60 s bound itself counts (docs/api/trace.md "at most 60 s"); only
    // 61 s had a test.
    let d = Dir::new("repeat-60");
    let f = d.path().join("t.jsonl");
    let lines = [
        line(1, &at(0), "a", json!({"x": 1}), 5, None),
        line(2, &at(60), "a", json!({"x": 1}), 5, None),
    ];
    fs::write(&f, lines.join("\n")).expect("write");
    let s = stats(&load(&f).expect("load"));
    assert_eq!(s.repeats.len(), 1, "{:?}", s.repeats);
    assert_eq!((s.repeats[0].tool.as_str(), s.repeats[0].count), ("a", 2));
}

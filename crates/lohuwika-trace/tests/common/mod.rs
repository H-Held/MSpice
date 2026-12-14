// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Helpers of the trace tests: scratch directories, the test tool, reading records.

#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};

use lohuwika_trace::{Trace, TraceOptions};
use serde_json::Value;

/// Empty scratch directory for one test; removed on drop.
pub struct Dir(pub PathBuf);

impl Dir {
    pub fn new(name: &str) -> Self {
        let p = std::env::temp_dir().join(format!("lohuwika-trace-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).expect("scratch directory");
        Self(p)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Options without home shortening unless set, so tests do not depend on `HOME`.
pub fn opts() -> TraceOptions {
    let mut o = TraceOptions::new("cli");
    o.home = None;
    o
}

/// Test tool: answer of exactly `size` bytes, or the error `T001` when `size` is 0.
pub fn test_tool(trace: &Trace, size: usize) -> Result<String, String> {
    let mut call = trace.call("test_tool", &serde_json::json!({ "size": size }));
    if size == 0 {
        call.error("T001", "size must be > 0");
        return Err("size must be > 0".to_owned());
    }
    let answer = "x".repeat(size);
    call.result(&answer);
    Ok(answer)
}

/// All `*.jsonl` files of `dir`, sorted.
pub fn trace_files(dir: &Path) -> Vec<PathBuf> {
    let mut f: Vec<PathBuf> = fs::read_dir(dir)
        .expect("read trace dir")
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
        .collect();
    f.sort();
    f
}

/// Records of all trace files in `dir`.
pub fn records(dir: &Path) -> Vec<Value> {
    trace_files(dir)
        .iter()
        .flat_map(|f| {
            fs::read_to_string(f)
                .expect("read trace")
                .lines()
                .map(|l| serde_json::from_str(l).expect("trace line is JSON"))
                .collect::<Vec<Value>>()
        })
        .collect()
}

/// Text of all files in `dir` (any extension).
pub fn all_text(dir: &Path) -> String {
    let mut t = String::new();
    for e in fs::read_dir(dir).expect("read dir").filter_map(Result::ok) {
        t.push_str(&fs::read_to_string(e.path()).unwrap_or_default());
    }
    t
}

/// One record line as `lohuwika-trace` writes it.
pub fn line(seq: u64, t: &str, tool: &str, args: Value, bytes: u64, error: Option<&str>) -> String {
    let (code, text) = match error {
        Some(c) => (
            Value::String(c.to_owned()),
            Value::String(format!("failed: {c}")),
        ),
        None => (Value::Null, Value::Null),
    };
    serde_json::json!({
        "seq": seq, "t_start": t, "duration_ms": seq as f64, "client": "cli", "tool": tool,
        "args": args, "args_bytes": 2, "result_bytes": bytes, "result_tokens_est": bytes.div_ceil(4),
        "detail": "none", "paged": false, "error_code": code, "error_text": text,
    })
    .to_string()
}

/// `2026-12-09T10:00:SS.000Z` for `s` seconds after 10:00 (s < 3600).
pub fn at(s: u64) -> String {
    format!("2026-12-09T10:{:02}:{:02}.000Z", s / 60, s % 60)
}

/// Fixture of C6: 5 identical `board_read` calls within 10 s, 3 equal `drc` errors in a row,
/// 12 `layout_info` calls of different sizes, one call 2 minutes later that is no repeat.
pub fn c6_fixture() -> String {
    let mut lines = Vec::new();
    let mut seq = 0;
    let mut next = |t: u64, tool: &str, args: Value, bytes: u64, err: Option<&str>| {
        seq += 1;
        lines.push(line(seq, &at(t), tool, args, bytes, err));
    };
    for k in 0..12u64 {
        next(
            k,
            "layout_info",
            serde_json::json!({"n": k}),
            1000 * (k + 1),
            None,
        );
    }
    for k in 0..5u64 {
        next(
            20 + 2 * k + 1,
            "board_read",
            serde_json::json!({"board": "a"}),
            50_000,
            None,
        );
    }
    for k in 0..3u64 {
        next(
            40 + k,
            "drc",
            serde_json::json!({"board": "a"}),
            10,
            Some("D001"),
        );
    }
    next(43, "drc", serde_json::json!({"board": "a"}), 900, None);
    next(
        200,
        "board_read",
        serde_json::json!({"board": "a"}),
        50_000,
        None,
    );
    lines.join("\n") + "\n"
}

/// Trace with, per `(tool, bytes, calls)`, `calls` calls of `tool`, each answer `bytes` bytes.
pub fn sized(tool_bytes: &[(&str, u64, usize)]) -> String {
    let mut out = String::new();
    let mut seq = 0;
    for (tool, bytes, calls) in tool_bytes {
        for _ in 0..*calls {
            seq += 1;
            out.push_str(&line(
                seq,
                &at(seq * 100),
                tool,
                serde_json::json!({"seq": seq}),
                *bytes,
                None,
            ));
            out.push('\n');
        }
    }
    out
}

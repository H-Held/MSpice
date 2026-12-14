// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Read trace files, statistics (R5) and comparison of two traces (R6).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::time;

/// Identical calls at most this far apart count as a repeat (R5, assumed).
pub const REPEAT_WINDOW_MS: i64 = 60_000;
/// Same error this often in a row is an error loop (R5).
pub const ERROR_LOOP_MIN: usize = 3;
/// Length of the list of largest answers.
pub const TOP_N: usize = 10;

/// One record read back.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// Index into [`Loaded::files`].
    pub file: usize,
    /// Line number in its file, from 1.
    pub line: usize,
    pub seq: u64,
    pub t_start_ms: i64,
    pub duration_ms: f64,
    pub tool: String,
    /// Arguments as compact JSON text.
    pub args: String,
    pub result_bytes: u64,
    pub result_tokens_est: u64,
    pub error_code: Option<String>,
    pub error_text: Option<String>,
}

/// Records of one or more trace files, in time order.
#[derive(Clone, Debug, Default)]
pub struct Loaded {
    pub files: Vec<PathBuf>,
    pub entries: Vec<Entry>,
    /// `skipped corrupt line <n> in <file>` per bad line.
    pub warnings: Vec<String>,
}

/// Load a trace file, or every `*.jsonl` file of a directory (sorted by name). Corrupt lines are
/// skipped with a warning; the rest is used.
pub fn load(path: &Path) -> Result<Loaded, String> {
    let files = if path.is_dir() {
        let rd =
            fs::read_dir(path).map_err(|e| format!("cannot read '{}': {e}", path.display()))?;
        let mut files: Vec<PathBuf> = rd
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.is_file() && p.extension().is_some_and(|x| x == "jsonl"))
            .collect();
        files.sort();
        if files.is_empty() {
            return Err(format!("no trace files (*.jsonl) in '{}'", path.display()));
        }
        files
    } else {
        vec![path.to_owned()]
    };
    let mut out = Loaded::default();
    for (fi, f) in files.iter().enumerate() {
        let text =
            fs::read_to_string(f).map_err(|e| format!("cannot read '{}': {e}", f.display()))?;
        for (n, line) in text.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            match parse_line(line, fi, n + 1) {
                Some(e) => out.entries.push(e),
                None => {
                    out.warnings
                        .push(format!("skipped corrupt line {} in {}", n + 1, f.display()))
                }
            }
        }
    }
    out.files = files;
    out.entries.sort_by_key(|e| (e.t_start_ms, e.file, e.line));
    Ok(out)
}

/// One JSON line to an [`Entry`]. `None` when JSON or a required field is wrong.
fn parse_line(line: &str, file: usize, line_no: usize) -> Option<Entry> {
    let v: Value = serde_json::from_str(line).ok()?;
    let o = v.as_object()?;
    let opt_text = |k: &str| -> Option<Option<String>> {
        match o.get(k)? {
            Value::Null => Some(None),
            Value::String(s) => Some(Some(s.clone())),
            _ => None,
        }
    };
    Some(Entry {
        file,
        line: line_no,
        seq: o.get("seq")?.as_u64()?,
        t_start_ms: time::parse_utc_ms(o.get("t_start")?.as_str()?)?,
        duration_ms: o.get("duration_ms")?.as_f64().filter(|d| *d >= 0.0)?,
        tool: o.get("tool")?.as_str()?.to_owned(),
        args: o.get("args")?.to_string(),
        result_bytes: o.get("result_bytes")?.as_u64()?,
        result_tokens_est: o.get("result_tokens_est")?.as_u64()?,
        error_code: opt_text("error_code")?,
        error_text: opt_text("error_text")?,
    })
}

/// Median; 0 for an empty list. Sorts `values`.
fn median(values: &mut [f64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    values.sort_by(f64::total_cmp);
    let n = values.len();
    if n % 2 == 1 {
        values[n / 2]
    } else {
        (values[n / 2 - 1] + values[n / 2]) / 2.0
    }
}

/// Figures of one tool.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolStats {
    pub tool: String,
    pub calls: u64,
    pub total_bytes: u64,
    pub max_bytes: u64,
    pub tokens_est: u64,
    pub median_ms: f64,
    pub median_bytes: f64,
    pub errors: u64,
}

/// Identical calls (same tool and arguments) with at most 60 s between neighbours.
#[derive(Clone, Debug, PartialEq)]
pub struct Repeat {
    pub tool: String,
    pub args: String,
    pub count: usize,
    pub first_seq: u64,
    pub span_ms: i64,
}

/// The same error of the same tool several times in a row.
#[derive(Clone, Debug, PartialEq)]
pub struct ErrorLoop {
    pub tool: String,
    pub error_code: String,
    pub error_text: String,
    pub count: usize,
    pub first_seq: u64,
}

/// Result of `lohuwika trace stats`.
#[derive(Clone, Debug, PartialEq)]
pub struct Stats {
    pub files: usize,
    pub calls: usize,
    /// Sorted by total answer size, largest first.
    pub tools: Vec<ToolStats>,
    /// Largest answers, at most [`TOP_N`], largest first.
    pub largest: Vec<Entry>,
    pub repeats: Vec<Repeat>,
    pub error_loops: Vec<ErrorLoop>,
}

/// Per-tool figures of loaded records.
pub fn tool_stats(entries: &[Entry]) -> Vec<ToolStats> {
    let mut by_tool: BTreeMap<&str, Vec<&Entry>> = BTreeMap::new();
    for e in entries {
        by_tool.entry(&e.tool).or_default().push(e);
    }
    let mut tools: Vec<ToolStats> = by_tool
        .into_iter()
        .map(|(tool, es)| {
            let mut ms: Vec<f64> = es.iter().map(|e| e.duration_ms).collect();
            let mut bytes: Vec<f64> = es.iter().map(|e| e.result_bytes as f64).collect();
            ToolStats {
                tool: tool.to_owned(),
                calls: es.len() as u64,
                total_bytes: es.iter().map(|e| e.result_bytes).sum(),
                max_bytes: es.iter().map(|e| e.result_bytes).max().unwrap_or(0),
                tokens_est: es.iter().map(|e| e.result_tokens_est).sum(),
                median_ms: median(&mut ms),
                median_bytes: median(&mut bytes),
                errors: es.iter().filter(|e| e.error_code.is_some()).count() as u64,
            }
        })
        .collect();
    tools.sort_by(|a, b| b.total_bytes.cmp(&a.total_bytes).then(a.tool.cmp(&b.tool)));
    tools
}

/// Statistics of loaded records (R5).
pub fn stats(loaded: &Loaded) -> Stats {
    let entries = &loaded.entries;

    let mut largest: Vec<Entry> = entries.clone();
    largest.sort_by(|a, b| {
        b.result_bytes
            .cmp(&a.result_bytes)
            .then(a.t_start_ms.cmp(&b.t_start_ms))
    });
    largest.truncate(TOP_N);

    let mut by_call: BTreeMap<(&str, &str), Vec<&Entry>> = BTreeMap::new();
    for e in entries {
        by_call.entry((&e.tool, &e.args)).or_default().push(e);
    }
    let mut repeats = Vec::new();
    for ((tool, args), es) in by_call {
        let mut run_start = 0;
        for i in 1..=es.len() {
            let ends = i == es.len() || es[i].t_start_ms - es[i - 1].t_start_ms > REPEAT_WINDOW_MS;
            if ends {
                if i - run_start >= 2 {
                    repeats.push(Repeat {
                        tool: tool.to_owned(),
                        args: args.to_owned(),
                        count: i - run_start,
                        first_seq: es[run_start].seq,
                        span_ms: es[i - 1].t_start_ms - es[run_start].t_start_ms,
                    });
                }
                run_start = i;
            }
        }
    }
    repeats.sort_by(|a, b| b.count.cmp(&a.count).then(a.tool.cmp(&b.tool)));

    let mut error_loops = Vec::new();
    let mut i = 0;
    while i < entries.len() {
        let Some(code) = &entries[i].error_code else {
            i += 1;
            continue;
        };
        let mut j = i + 1;
        while j < entries.len()
            && entries[j].tool == entries[i].tool
            && entries[j].error_code.as_ref() == Some(code)
        {
            j += 1;
        }
        if j - i >= ERROR_LOOP_MIN {
            error_loops.push(ErrorLoop {
                tool: entries[i].tool.clone(),
                error_code: code.clone(),
                error_text: entries[i].error_text.clone().unwrap_or_default(),
                count: j - i,
                first_seq: entries[i].seq,
            });
        }
        i = j;
    }

    Stats {
        files: loaded.files.len(),
        calls: entries.len(),
        tools: tool_stats(entries),
        largest,
        repeats,
        error_loops,
    }
}

/// Number with up to 3 decimals, no trailing zeros (milliseconds, seconds, byte medians).
fn decimal_text(v: f64) -> String {
    let s = format!("{v:.3}");
    s.trim_end_matches('0').trim_end_matches('.').to_owned()
}

impl Stats {
    /// Report for people.
    pub fn to_text(&self, loaded: &Loaded) -> String {
        let mut t = String::new();
        let _ = writeln!(
            t,
            "trace stats: {} calls, {} tools, {} files",
            self.calls,
            self.tools.len(),
            self.files
        );
        let _ = writeln!(t, "result_tokens_est = result_bytes / 4, an estimate");
        let _ = writeln!(
            t,
            "\n{:<24} {:>7} {:>14} {:>12} {:>12} {:>11} {:>7}",
            "tool", "calls", "result_bytes", "max_bytes", "tokens_est", "median_ms", "errors"
        );
        for s in &self.tools {
            let _ = writeln!(
                t,
                "{:<24} {:>7} {:>14} {:>12} {:>12} {:>11} {:>7}",
                s.tool,
                s.calls,
                s.total_bytes,
                s.max_bytes,
                s.tokens_est,
                decimal_text(s.median_ms),
                s.errors
            );
        }
        let _ = writeln!(t, "\nlargest answers (top {TOP_N}):");
        for (k, e) in self.largest.iter().enumerate() {
            let file = loaded
                .files
                .get(e.file)
                .and_then(|f| f.file_name())
                .map(|f| f.to_string_lossy().into_owned())
                .unwrap_or_default();
            let _ = writeln!(
                t,
                "  {:>2}. {} seq {}: {} bytes ({file}, line {})",
                k + 1,
                e.tool,
                e.seq,
                e.result_bytes,
                e.line
            );
        }
        let _ = writeln!(
            t,
            "\nrepeated identical calls (same tool and args, at most 60 s apart):"
        );
        if self.repeats.is_empty() {
            let _ = writeln!(t, "  none");
        }
        for r in &self.repeats {
            let _ = writeln!(
                t,
                "  {} x{} within {} s from seq {}, args {}",
                r.tool,
                r.count,
                decimal_text(r.span_ms as f64 / 1000.0),
                r.first_seq,
                r.args
            );
        }
        let _ = writeln!(
            t,
            "\nerror loops (same error {ERROR_LOOP_MIN} or more times in a row):"
        );
        if self.error_loops.is_empty() {
            let _ = writeln!(t, "  none");
        }
        for l in &self.error_loops {
            let _ = writeln!(
                t,
                "  {} {} x{} from seq {}: {}",
                l.tool, l.error_code, l.count, l.first_seq, l.error_text
            );
        }
        t
    }

    /// Report as JSON.
    pub fn to_json(&self, loaded: &Loaded) -> Value {
        json!({
            "files": loaded.files.iter().map(|f| f.display().to_string()).collect::<Vec<_>>(),
            "calls": self.calls,
            "tokens_note": "result_tokens_est = result_bytes / 4, an estimate",
            "tools": self.tools.iter().map(|s| json!({
                "tool": s.tool, "calls": s.calls, "result_bytes": s.total_bytes,
                "max_result_bytes": s.max_bytes, "result_tokens_est": s.tokens_est,
                "median_duration_ms": s.median_ms, "errors": s.errors,
            })).collect::<Vec<_>>(),
            "largest": self.largest.iter().map(|e| json!({
                "tool": e.tool, "seq": e.seq, "result_bytes": e.result_bytes,
                "file": loaded.files.get(e.file).map(|f| f.display().to_string()),
                "line": e.line,
            })).collect::<Vec<_>>(),
            "repeats": self.repeats.iter().map(|r| json!({
                "tool": r.tool, "args": serde_json::from_str::<Value>(&r.args).unwrap_or(Value::Null),
                "count": r.count, "first_seq": r.first_seq, "span_ms": r.span_ms,
            })).collect::<Vec<_>>(),
            "error_loops": self.error_loops.iter().map(|l| json!({
                "tool": l.tool, "error_code": l.error_code, "error_text": l.error_text,
                "count": l.count, "first_seq": l.first_seq,
            })).collect::<Vec<_>>(),
            "warnings": loaded.warnings,
        })
    }
}

/// Whether a tool exists in both traces or only in one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Presence {
    Both,
    /// Only in the new trace.
    New,
    /// Only in the old trace.
    Gone,
}

impl Presence {
    pub fn as_str(self) -> &'static str {
        match self {
            Presence::Both => "both",
            Presence::New => "new",
            Presence::Gone => "gone",
        }
    }
}

/// A percent change above `limit`; `None` (infinite growth) always is.
pub fn above(pct: Option<f64>, limit: f64) -> bool {
    match pct {
        Some(p) => p > limit,
        None => true,
    }
}

/// Change of one tool between two traces.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolChange {
    pub tool: String,
    pub presence: Presence,
    pub old_total: u64,
    pub new_total: u64,
    pub old_median: f64,
    pub new_median: f64,
}

/// Percent change; `None` when the old value is 0 and the new one is not (infinite growth).
pub fn percent(old: f64, new: f64) -> Option<f64> {
    if old == 0.0 {
        return if new == 0.0 { Some(0.0) } else { None };
    }
    Some((new - old) / old * 100.0)
}

/// `+50 %`, `-12.5 %`, `+inf %`.
pub fn percent_text(p: Option<f64>) -> String {
    match p {
        None => "+inf %".to_owned(),
        Some(p) => {
            let r = (p * 10.0).round() / 10.0;
            let s = format!("{r:+.1}");
            format!("{} %", s.trim_end_matches(".0"))
        }
    }
}

impl ToolChange {
    pub fn total_pct(&self) -> Option<f64> {
        percent(self.old_total as f64, self.new_total as f64)
    }

    pub fn median_pct(&self) -> Option<f64> {
        percent(self.old_median, self.new_median)
    }

    /// Growth above `limit` percent in total or median answer size. Tools in only one trace
    /// never count.
    pub fn grew_above(&self, limit: f64) -> bool {
        self.presence == Presence::Both
            && [self.total_pct(), self.median_pct()]
                .iter()
                .any(|p| above(*p, limit))
    }
}

/// [`tool_stats`] keyed by tool name.
fn stats_by_tool(entries: &[Entry]) -> BTreeMap<String, ToolStats> {
    tool_stats(entries)
        .into_iter()
        .map(|s| (s.tool.clone(), s))
        .collect()
}

/// Per-tool change of total and median `result_bytes` (R6), sorted by tool name.
pub fn compare(old: &Loaded, new: &Loaded) -> Vec<ToolChange> {
    let old_s = stats_by_tool(&old.entries);
    let new_s = stats_by_tool(&new.entries);
    let mut names: Vec<&String> = old_s.keys().chain(new_s.keys()).collect();
    names.sort();
    names.dedup();
    names
        .into_iter()
        .map(|t| {
            let (o, n) = (old_s.get(t), new_s.get(t));
            ToolChange {
                tool: t.clone(),
                presence: match (o, n) {
                    (Some(_), Some(_)) => Presence::Both,
                    (None, _) => Presence::New,
                    (_, None) => Presence::Gone,
                },
                old_total: o.map_or(0, |s| s.total_bytes),
                new_total: n.map_or(0, |s| s.total_bytes),
                old_median: o.map_or(0.0, |s| s.median_bytes),
                new_median: n.map_or(0.0, |s| s.median_bytes),
            }
        })
        .collect()
}

/// Report of [`compare`] for people.
pub fn compare_text(changes: &[ToolChange]) -> String {
    let mut t = String::new();
    let _ = writeln!(
        t,
        "{:<24} {:>8} {:>12} {:>12} {:>10} {:>12} {:>12} {:>10}",
        "tool", "status", "old_total", "new_total", "total", "old_median", "new_median", "median"
    );
    for c in changes {
        let (tp, mp) = match c.presence {
            Presence::Both => (percent_text(c.total_pct()), percent_text(c.median_pct())),
            _ => ("-".to_owned(), "-".to_owned()),
        };
        let _ = writeln!(
            t,
            "{:<24} {:>8} {:>12} {:>12} {:>10} {:>12} {:>12} {:>10}",
            c.tool,
            c.presence.as_str(),
            c.old_total,
            c.new_total,
            tp,
            decimal_text(c.old_median),
            decimal_text(c.new_median),
            mp
        );
    }
    t
}

/// Report of [`compare`] as JSON.
pub fn compare_json(changes: &[ToolChange]) -> Value {
    Value::Array(
        changes
            .iter()
            .map(|c| {
                json!({
                    "tool": c.tool, "status": c.presence.as_str(),
                    "old_total_result_bytes": c.old_total, "new_total_result_bytes": c.new_total,
                    "total_change_percent": if c.presence == Presence::Both { json!(c.total_pct()) } else { Value::Null },
                    "old_median_result_bytes": c.old_median, "new_median_result_bytes": c.new_median,
                    "median_change_percent": if c.presence == Presence::Both { json!(c.median_pct()) } else { Value::Null },
                })
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn median_of_odd_and_even_lists() {
        assert_eq!(median(&mut [3.0, 1.0, 2.0]), 2.0);
        assert_eq!(median(&mut [4.0, 1.0, 2.0, 3.0]), 2.5);
        assert_eq!(median(&mut []), 0.0);
    }

    #[test]
    fn percent_texts() {
        assert_eq!(percent_text(percent(100.0, 150.0)), "+50 %");
        assert_eq!(percent_text(percent(200.0, 175.0)), "-12.5 %");
        assert_eq!(percent_text(percent(0.0, 5.0)), "+inf %");
        assert_eq!(percent_text(percent(0.0, 0.0)), "+0 %");
    }

    #[test]
    fn wrong_field_types_make_a_line_corrupt() {
        let good = r#"{"seq":1,"t_start":"2026-12-09T09:00:00.000Z","duration_ms":1.5,"tool":"a","args":{},"result_bytes":4,"result_tokens_est":1,"error_code":null,"error_text":null}"#;
        assert!(parse_line(good, 0, 1).is_some());
        for (from, to) in [
            ("\"seq\":1", "\"seq\":-1"),
            ("\"duration_ms\":1.5", "\"duration_ms\":-1"),
            ("\"result_bytes\":4", "\"result_bytes\":\"4\""),
            ("\"error_code\":null", "\"error_code\":5"),
            (
                "\"t_start\":\"2026-12-09T09:00:00.000Z\"",
                "\"t_start\":\"yesterday\"",
            ),
            (",\"tool\":\"a\"", ""),
        ] {
            assert!(parse_line(&good.replace(from, to), 0, 1).is_none(), "{to}");
        }
    }
}

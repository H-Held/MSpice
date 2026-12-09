// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors
//! Run report files of `mspice run --report json|junit <file>` (MSpice#055). Format:
//! `docs/api/report.md`, schema `docs/api/report.schema.json`.

use std::fmt::Write as _;
use std::io::{self, Write};
use std::path::Path;
use std::time::Duration;

use mspice_spice::import::Diagnostic;
use mspice_spice::measure::{Outcome, Verdict};
use serde_json::{json, Value};

use crate::measure_cmd::number;
use crate::{RunOutcome, EXIT_CHECK, EXIT_OK, EXIT_USAGE};

/// Version of the report format.
pub(crate) const REPORT_VERSION: &str = "1.0";
/// Code of netlist errors that have no own code (file not readable, invalid line).
pub(crate) const INPUT: &str = "E1012";
/// Code of a failed simulation or an unwritable CSV file.
pub(crate) const RUN: &str = "E1013";

/// Report file format.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Format {
    Json,
    Junit,
}

impl Format {
    pub(crate) fn parse(text: &str) -> Option<Self> {
        match text {
            "json" => Some(Format::Json),
            "junit" => Some(Format::Junit),
            _ => None,
        }
    }
}

/// Usage error with a code: `mspice: error E10nn: <msg>`, hint, exit 2.
pub(crate) fn usage_code(err: &mut dyn Write, code: &str, msg: &str) -> i32 {
    let _ = writeln!(err, "mspice: error {code}: {msg}");
    let _ = writeln!(err, "Run 'mspice --help' for usage.");
    EXIT_USAGE
}

/// Code and text of an import diagnostic: its own code (`E1000: ...`) or [`INPUT`]; text
/// `<file>:<line>: <message>`.
pub(crate) fn diagnostic(d: &Diagnostic) -> (String, String) {
    let m = d.message.as_str();
    let coded = m.len() > 6
        && m.starts_with('E')
        && m[1..5].bytes().all(|b| b.is_ascii_digit())
        && m.as_bytes()[5] == b':';
    let (code, text) = if coded {
        (m[..5].to_owned(), m[6..].trim_start())
    } else {
        (INPUT.to_owned(), m)
    };
    let place = match (d.file.is_empty(), d.line) {
        (true, _) => String::new(),
        (false, 0) => format!("{}: ", d.file),
        (false, line) => format!("{}:{line}: ", d.file),
    };
    (code, format!("{place}{text}"))
}

/// Everything a report file holds.
pub(crate) struct Report {
    netlist: String,
    status: &'static str,
    duration_ms: u64,
    outcomes: Vec<Outcome>,
    errors: Vec<(String, String)>,
}

impl Report {
    pub(crate) fn new(netlist: &str, run: &RunOutcome, took: Duration) -> Self {
        let status = match run.code {
            EXIT_OK => "ok",
            EXIT_CHECK => "failed",
            _ => "error",
        };
        Self {
            netlist: netlist.to_owned(),
            status,
            duration_ms: u64::try_from(took.as_millis()).unwrap_or(u64::MAX),
            outcomes: run.outcomes.clone(),
            errors: run.errors.clone(),
        }
    }

    /// The JSON object (R1).
    pub(crate) fn json(&self) -> Value {
        let measurements: Vec<Value> = self
            .outcomes
            .iter()
            .map(|o| {
                json!({
                    "name": o.name,
                    "value": o.value,
                    "unit": o.unit,
                    "min": o.check.and_then(|c| c.min),
                    "max": o.check.and_then(|c| c.max),
                    "result": o.verdict.as_str(),
                })
            })
            .collect();
        let errors: Vec<Value> = self
            .errors
            .iter()
            .map(|(code, message)| json!({ "code": code, "message": message }))
            .collect();
        json!({
            "report_version": REPORT_VERSION,
            "mspice": mspice_core::version::version(),
            "netlist": self.netlist,
            "status": self.status,
            "duration_ms": self.duration_ms,
            "measurements": measurements,
            "errors": errors,
        })
    }

    /// JUnit XML (R2): one testcase per `.check`, or one testcase `simulation` with the
    /// error when the run stopped with exit code 1.
    pub(crate) fn junit(&self) -> String {
        let suite = Path::new(&self.netlist).file_name().map_or_else(
            || self.netlist.clone(),
            |n| n.to_string_lossy().into_owned(),
        );
        let mut cases = String::new();
        let (mut tests, mut failures, mut errors) = (0, 0, 0);
        if self.status == "error" {
            tests = 1;
            errors = 1;
            let text: Vec<String> = self
                .errors
                .iter()
                .map(|(code, message)| format!("{code}: {message}"))
                .collect();
            let _ = writeln!(
                cases,
                "  <testcase name=\"simulation\" classname=\"{}\">\n    <error message=\"{}\"/>\n  </testcase>",
                attr(&suite),
                attr(&text.join("; "))
            );
        } else {
            for o in self
                .outcomes
                .iter()
                .filter(|o| o.verdict != Verdict::Unchecked)
            {
                tests += 1;
                if o.verdict == Verdict::Fail {
                    failures += 1;
                    let _ = writeln!(
                        cases,
                        "  <testcase name=\"{}\" classname=\"{}\">\n    <failure message=\"{}\"/>\n  </testcase>",
                        attr(&o.name),
                        attr(&suite),
                        attr(&failure_text(o))
                    );
                } else {
                    let _ = writeln!(
                        cases,
                        "  <testcase name=\"{}\" classname=\"{}\"/>",
                        attr(&o.name),
                        attr(&suite)
                    );
                }
            }
        }
        // Milliseconds as seconds with 3 decimals: no float rounding.
        let time = format!("{}.{:03}", self.duration_ms / 1000, self.duration_ms % 1000);
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<testsuite name=\"{}\" tests=\"{tests}\" failures=\"{failures}\" errors=\"{errors}\" time=\"{time}\">\n{cases}</testsuite>\n",
            attr(&suite)
        )
    }
}

/// `value <v> <unit> outside [<min>, <max>]` (R2); `undefined` for an undefined value.
fn failure_text(o: &Outcome) -> String {
    let value = o
        .value
        .map_or_else(|| "undefined".to_owned(), |v| number(Some(v)));
    format!(
        "value {value} {} outside [{}, {}]",
        o.unit,
        number(o.check.and_then(|c| c.min)),
        number(o.check.and_then(|c| c.max))
    )
}

/// Text for an XML attribute value in double quotes: `&`, `<`, `>`, `"`, `'` and control
/// characters escaped; characters XML 1.0 forbids become U+FFFD.
pub(crate) fn attr(text: &str) -> String {
    let mut s = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => s.push_str("&amp;"),
            '<' => s.push_str("&lt;"),
            '>' => s.push_str("&gt;"),
            '"' => s.push_str("&quot;"),
            '\'' => s.push_str("&apos;"),
            '\t' | '\n' | '\r' => {
                let _ = write!(s, "&#{};", u32::from(c));
            }
            c if u32::from(c) < 0x20 || c == '\u{FFFE}' || c == '\u{FFFF}' => s.push('\u{FFFD}'),
            c => s.push(c),
        }
    }
    s
}

/// Write the report in `format` to `path`.
pub(crate) fn write(report: &Report, format: Format, path: &str) -> io::Result<()> {
    let text = match format {
        Format::Json => {
            let mut t = serde_json::to_string_pretty(&report.json()).map_err(io::Error::other)?;
            t.push('\n');
            t
        }
        Format::Junit => report.junit(),
    };
    std::fs::write(path, text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attribute_escaping() {
        assert_eq!(
            attr(r#"a<b>&"c"'d'"#),
            "a&lt;b&gt;&amp;&quot;c&quot;&apos;d&apos;"
        );
        assert_eq!(attr("x\ny\u{1}"), "x&#10;y\u{FFFD}");
    }

    #[test]
    fn diagnostic_code_and_place() {
        let d = Diagnostic {
            file: "a.cir".into(),
            line: 3,
            message: "E1000: .meas m: unknown signal 'v(x)'".into(),
        };
        assert_eq!(
            diagnostic(&d),
            (
                "E1000".into(),
                "a.cir:3: .meas m: unknown signal 'v(x)'".into()
            )
        );
        let d = Diagnostic {
            file: "a.cir".into(),
            line: 0,
            message: "no .tran".into(),
        };
        assert_eq!(diagnostic(&d), ("E1012".into(), "a.cir: no .tran".into()));
    }
}

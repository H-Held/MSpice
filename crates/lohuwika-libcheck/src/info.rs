// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Commands that do not read part files: `explain`, `codes` and `selftest`.

use lohuwika_libformat::diag::{find_code, CODES};
use lohuwika_libformat::util::{json_escape, suggest};

use crate::cli::{err, out, out_bytes, parse_options, usage_error, EXIT_ERRORS, EXIT_OK};
use crate::docs::EXPLAIN_DOCS;

/// The embedded long explanation of a code, as bytes.
fn find_doc(code: &str) -> Option<&'static [u8]> {
    EXPLAIN_DOCS
        .iter()
        .find(|(c, _)| *c == code)
        .map(|(_, text)| *text)
}

/// `explain <code>`.
pub fn cmd_explain(args: &[String]) -> i32 {
    if args.len() != 1 {
        return usage_error(
            "explain needs exactly one code, e.g. `lohuwika-libcheck explain E0004`",
        );
    }
    let Some(c) = find_code(&args[0]) else {
        let codes: Vec<&str> = CODES.iter().map(|c| c.code).collect();
        let s = suggest(&args[0], &codes);
        let did = if s.is_empty() {
            String::new()
        } else {
            format!("; did you mean `{s}`?")
        };
        return usage_error(&format!(
            "unknown code `{}`{did} Run `lohuwika-libcheck codes` for the list.",
            args[0]
        ));
    };
    match find_doc(c.code) {
        Some(doc) => {
            out_bytes(doc);
            EXIT_OK
        }
        None => {
            out(&format!(
                "{}: {}\n\n(no long explanation available)\n",
                c.code, c.title
            ));
            EXIT_OK
        }
    }
}

/// `codes [--format=text|json]`.
pub fn cmd_codes(args: &[String]) -> i32 {
    let o = match parse_options(args, false) {
        Ok(o) => o,
        Err(e) => return usage_error(&e),
    };
    if !o.paths.is_empty() {
        return usage_error("codes takes no arguments");
    }
    let mut s = String::new();
    if o.format == "json" {
        s.push_str("[\n");
        for (i, c) in CODES.iter().enumerate() {
            if i > 0 {
                s.push_str(",\n");
            }
            s.push_str(&format!(
                "  {{\"code\": \"{}\", \"severity\": \"{}\", \"title\": \"{}\"}}",
                c.code,
                c.severity.name(),
                json_escape(c.title)
            ));
        }
        s.push_str("\n]\n");
    } else {
        for c in CODES {
            let sev = format!("{:<8}", c.severity.name());
            s.push_str(&format!("{}  {}{}\n", c.code, sev, c.title));
        }
    }
    out(&s);
    EXIT_OK
}

/// `selftest`: every code has an explanation and every explanation a code.
pub fn cmd_selftest() -> i32 {
    selftest_with(EXPLAIN_DOCS)
}

/// The selftest over a given set of explanations.
pub fn selftest_with(docs: &[(&str, &[u8])]) -> i32 {
    let mut bad = 0usize;
    for c in CODES {
        let found = docs
            .iter()
            .find(|(code, _)| *code == c.code)
            .map(|(_, text)| *text);
        match found {
            None => {
                err(&format!("missing explanation: docs/errors/{}.md\n", c.code));
                bad += 1;
                continue;
            }
            Some(doc) => {
                let text = String::from_utf8_lossy(doc);
                for section in ["## Wrong", "## Correct"] {
                    if !text.contains(section) {
                        err(&format!("{}.md: missing section `{section}`\n", c.code));
                        bad += 1;
                    }
                }
                if !text.starts_with(&format!("# {}", c.code)) {
                    err(&format!(
                        "{}.md: first line must be `# {}: ...`\n",
                        c.code, c.code
                    ));
                    bad += 1;
                }
            }
        }
    }
    for (code, _) in docs {
        if find_code(code).is_none() {
            err(&format!(
                "explanation without code: docs/errors/{code}.md\n"
            ));
            bad += 1;
        }
    }
    if bad > 0 {
        return EXIT_ERRORS;
    }
    out(&format!(
        "selftest: {} codes, all documented\n",
        CODES.len()
    ));
    EXIT_OK
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A well-formed explanation for every code of the table.
    fn complete_docs() -> Vec<(&'static str, Vec<u8>)> {
        CODES
            .iter()
            .map(|c| {
                (
                    c.code,
                    format!("# {}: x\n\n## Wrong\n\n## Correct\n", c.code).into_bytes(),
                )
            })
            .collect()
    }

    fn as_slices<'a>(docs: &'a [(&'static str, Vec<u8>)]) -> Vec<(&'static str, &'a [u8])> {
        docs.iter().map(|(c, t)| (*c, t.as_slice())).collect()
    }

    #[test]
    fn selftest_passes_on_complete_docs() {
        let docs = complete_docs();
        assert_eq!(selftest_with(&as_slices(&docs)), EXIT_OK);
    }

    #[test]
    fn selftest_fails_on_missing_explanation() {
        let mut docs = complete_docs();
        docs.retain(|(c, _)| *c != "E0001");
        assert_eq!(selftest_with(&as_slices(&docs)), EXIT_ERRORS);
    }

    #[test]
    fn selftest_fails_on_missing_section_and_bad_heading() {
        let bad: Vec<(&str, Vec<u8>)> = CODES
            .iter()
            .map(|c| (c.code, b"# nope\n".to_vec()))
            .collect();
        assert_eq!(selftest_with(&as_slices(&bad)), EXIT_ERRORS);
    }

    #[test]
    fn selftest_fails_on_explanation_without_code() {
        let mut docs = complete_docs();
        docs.push(("E9999", b"# E9999: x\n\n## Wrong\n\n## Correct\n".to_vec()));
        assert_eq!(selftest_with(&as_slices(&docs)), EXIT_ERRORS);
    }

    #[test]
    fn embedded_docs_pass_selftest() {
        assert_eq!(cmd_selftest(), EXIT_OK);
    }
}

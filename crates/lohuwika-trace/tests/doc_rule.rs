// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! C9: `docs/api/trace.md` states the rule for `detail`, paging and `truncated` (R7).

use std::fs;

const DOC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/api/trace.md");

/// Terms the rule section must contain; returns the missing ones.
fn missing_rule_terms(doc: &str) -> Vec<&'static str> {
    let Some(start) = doc.find("## Rule for tools with large answers") else {
        return vec!["## Rule for tools with large answers"];
    };
    let section = &doc[start..];
    let section = section[3..]
        .find("\n## ")
        .map_or(section, |end| &section[..end + 3]);
    [
        "`detail`",
        "`summary`",
        "`full`",
        "`page`",
        "`page_size`",
        "only on request",
        "\"truncated\": true",
        "Never cut silently",
        "No hard size limit",
    ]
    .into_iter()
    .filter(|t| !section.contains(t))
    .collect()
}

#[test]
fn c9_rule_for_detail_paging_and_truncated_is_documented() {
    let doc = fs::read_to_string(DOC).expect("docs/api/trace.md exists");
    assert_eq!(missing_rule_terms(&doc), Vec::<&str>::new());
}

#[test]
fn c9_check_finds_a_missing_term() {
    let doc = fs::read_to_string(DOC).expect("docs/api/trace.md exists");
    let broken = doc.replace("\"truncated\": true", "\"cut\": true");
    assert_eq!(missing_rule_terms(&broken), vec!["\"truncated\": true"]);
    // A term only outside the rule section does not count.
    let moved = doc.replace("## Rule for tools with large answers", "## Other");
    assert_eq!(
        missing_rule_terms(&moved),
        vec!["## Rule for tools with large answers"]
    );
}

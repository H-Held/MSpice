// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors
//! `docs/api/layout.md` describes CLI, config format, JSON fields and every error code.

use std::fs;

const DOC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/api/layout.md");
const SRC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src");

/// Required parts of the doc that are missing.
fn missing(doc: &str, codes: &[String]) -> Vec<String> {
    let mut need: Vec<String> = [
        "## Command line",
        "## Exit codes and errors",
        "## Config file `mspice-layout.toml`",
        "## JSON (`--json`)",
        "## Baseline (`--save-baseline`, `--compare`)",
        "`board_sha256`, `config_sha256`",
        "`truncated`",
        "[[group]]",
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    need.extend(codes.iter().map(|c| format!("| {c} |")));
    need.into_iter()
        .filter(|n| !doc.contains(n.as_str()))
        .collect()
}

/// Every `"E07nn"` used in the source.
fn codes_in_source() -> Vec<String> {
    let mut codes = Vec::new();
    for e in fs::read_dir(SRC).expect("src").filter_map(Result::ok) {
        let text = fs::read_to_string(e.path()).unwrap_or_default();
        let mut rest = text.as_str();
        while let Some(p) = rest.find("\"E07") {
            let code = &rest[p + 1..p + 6];
            if code[1..].chars().all(|c| c.is_ascii_digit()) && !codes.iter().any(|c| c == code) {
                codes.push(code.to_owned());
            }
            rest = &rest[p + 4..];
        }
    }
    codes.sort();
    codes
}

#[test]
fn doc_covers_cli_config_json_and_all_codes() {
    let codes = codes_in_source();
    assert_eq!(codes.first().map(String::as_str), Some("E0700"));
    assert!(codes.len() >= 9, "{codes:?}");
    let doc = fs::read_to_string(DOC).expect("docs/api/layout.md");
    assert_eq!(missing(&doc, &codes), Vec::<String>::new());
}

#[test]
fn doc_check_finds_a_missing_code() {
    let doc = fs::read_to_string(DOC).expect("docs/api/layout.md");
    let broken = doc.replace("| E0704 |", "| E07O4 |");
    assert_eq!(
        missing(&broken, &codes_in_source()),
        vec!["| E0704 |".to_owned()]
    );
}

#[test]
fn doc_covers_the_dc_tool_and_its_codes() {
    // MSpice#036: every `E09nn` of the source has a row, and the dc sections exist.
    let mut codes = Vec::new();
    let dc_dir = format!("{SRC}/dc");
    for dir in [SRC, dc_dir.as_str()] {
        for e in fs::read_dir(dir).expect("src").filter_map(Result::ok) {
            let text = fs::read_to_string(e.path()).unwrap_or_default();
            let mut rest = text.as_str();
            while let Some(p) = rest.find("\"E09") {
                let code = rest[p + 1..p + 6].to_owned();
                if !codes.contains(&code) {
                    codes.push(code);
                }
                rest = &rest[p + 4..];
            }
        }
    }
    codes.sort();
    assert_eq!(codes, ["E0900", "E0901", "E0902", "E0903", "E0904"]);
    let doc = fs::read_to_string(DOC).expect("docs/api/layout.md");
    for need in codes.iter().map(|c| format!("| {c} |")).chain(
        [
            "## Tool `dc`: DC current in the copper (MSpice#036)",
            "[[dc_source]]",
            "[[dc_element]]",
            "`--loss-out <file>`",
            "`conservation_error_ppb`",
        ]
        .map(str::to_owned),
    ) {
        assert!(doc.contains(&need), "missing in layout.md: {need}");
    }
}

#[test]
fn doc_covers_the_field_tool_and_its_codes() {
    // MSpice#046: every `E094n` of `src/field` has a row, and the field sections exist.
    let text = fs::read_to_string(format!("{SRC}/field/mod.rs")).expect("field source");
    let mut codes: Vec<String> = text
        .match_indices("\"E094")
        .map(|(p, _)| text[p + 1..p + 6].to_owned())
        .collect();
    codes.sort();
    codes.dedup();
    assert_eq!(codes, ["E0940", "E0941", "E0942"]);
    let doc = fs::read_to_string(DOC).expect("docs/api/layout.md");
    for need in codes.iter().map(|c| format!("| {c} |")).chain(
        [
            "## Tool `field`: current flow on the board (MSpice#046)",
            "[field]",
            "`--view <file>`",
            "`hotspots.necks`",
            "Henry agreed to mV",
        ]
        .map(str::to_owned),
    ) {
        assert!(doc.contains(&need), "missing in layout.md: {need}");
    }
}

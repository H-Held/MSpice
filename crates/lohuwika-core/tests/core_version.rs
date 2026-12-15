// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Port of tests/core_version_test.cpp (ctest `core_version`): linkage and exported version.

/// `Ok` if `text` has the form `x.y.z` or `x.y.z-pre` (digits without leading zeros,
/// pre-release of non-empty identifiers separated by `.`, each of ASCII letters, digits and
/// `-`).
fn version_form(text: &str) -> Result<(), String> {
    let (core, pre) = match text.split_once('-') {
        Some((core, pre)) => (core, Some(pre)),
        None => (text, None),
    };
    let parts: Vec<&str> = core.split('.').collect();
    let number = |p: &str| {
        !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) && (p == "0" || !p.starts_with('0'))
    };
    if parts.len() != 3 || !parts.iter().all(|p| number(p)) {
        return Err(format!("not x.y.z: {text:?}"));
    }
    if let Some(pre) = pre {
        let ok = pre
            .split('.')
            .all(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'));
        if !ok {
            return Err(format!("bad pre-release: {text:?}"));
        }
    }
    Ok(())
}

// TC-132-1: was `version() == "0.1.0-dev"`; a release (drop `-dev`) failed it
// (LoHuWiKa#132, LoHuWiKa#115 R4). Now the Cargo version plus its form.
#[test]
fn version_string() {
    let v = lohuwika_core::version::version();
    assert_eq!(v, env!("CARGO_PKG_VERSION"));
    assert_eq!(version_form(v), Ok(()));
}

#[test]
fn version_form_accepts_releases_and_pre_releases() {
    for ok in [
        "0.1.0-dev",
        "0.1.0",
        "1.0.0",
        "10.20.30",
        "1.2.3-rc.1",
        "1.0.0-rc-1",
    ] {
        assert_eq!(version_form(ok), Ok(()), "{ok}");
    }
}

#[test]
fn version_form_rejects_wrong_texts() {
    for (bad, msg) in [
        ("", "not x.y.z: \"\""),
        ("0.1", "not x.y.z: \"0.1\""),
        ("0.1.0.0", "not x.y.z: \"0.1.0.0\""),
        (" 0.1.0", "not x.y.z: \" 0.1.0\""),
        ("0.01.0", "not x.y.z: \"0.01.0\""),
        ("v0.1.0", "not x.y.z: \"v0.1.0\""),
        ("0.1.0-", "bad pre-release: \"0.1.0-\""),
        ("0.1.0-dev ", "bad pre-release: \"0.1.0-dev \""),
        ("0.1.0-a..b", "bad pre-release: \"0.1.0-a..b\""),
        ("0.1.0-dev.", "bad pre-release: \"0.1.0-dev.\""),
    ] {
        assert_eq!(version_form(bad), Err(msg.to_owned()), "{bad}");
    }
}

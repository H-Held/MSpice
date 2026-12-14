# 138 - Version tests: one pre-release rule in CLI and core

- Status: in-progress
- Difficulty: easy (two test helpers, no product code)
- Task: none
- Requested by: cleanup 133 (bug found in review)
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/138-version-form-pre-release
- Merge into: dev
- Needs: none
- Related: 132, 133
- Decision: none
- Version impact: none

## Goal

MSpice#132 added two local form checkers for the version `x.y.z[-pre]`:
`version_line` in `crates/mspice-cli/tests/version.rs` and `version_form` in
`crates/mspice-core/tests/core_version.rs`. They disagree on the pre-release
part:

- CLI `version_line`: splits at the first `-` and allows only ASCII letters,
  digits and `.` after it. A valid SemVer pre-release with `-` inside
  (`1.0.0-rc-1`) fails with `not x.y.z[-pre]: "1.0.0-rc-1"`; empty
  identifiers (`0.1.0-a..b`, `0.1.0-dev.`) pass.
- core `version_form`: allows `-` inside and rejects empty identifiers
  (`bad pre-release: "0.1.0-a..b"`).

A release or pre-release with such a version would fail `c3_plain_version_unchanged`
although the binary is right, or pass a malformed version. Both tests must
apply the same rule (SemVer 2.0.0 pre-release: dot-separated non-empty
identifiers of `[0-9A-Za-z-]`).

## Requirements

- R1: `version_line` and `version_form` accept and reject the same versions.
- R2: `1.0.0-rc-1` and `1.2.3-rc.1` pass both; `0.1.0-a..b`, `0.1.0-dev.`,
  `0.1.0-` fail both with exact texts.

## Edge cases and errors

- Positive: `0.1.0-dev`, `0.1.0`, `1.0.0-rc-1`, `1.2.3-rc.1` pass.
- Negative: `0.1.0-a..b`, `0.1.0-dev.` fail in `c3_wrong_version_lines_fail`
  (exact text). Today they pass there: the new cases fail on `dev` first.

## Affected areas

- `crates/mspice-cli/tests/version.rs` (`version_line`, `c3_wrong_version_lines_fail`).
- `crates/mspice-core/tests/core_version.rs` only if the rule there changes.

## Out of scope

- Product code, `Cargo.toml` version, the `mspice --version` output.
- A shared crate or a `semver` dependency (decision of 132 stays).

## Decisions and assumptions

- 2026-12-14: found by cleanup 133 (finding E1); test-only bug, no user effect.
  New expected texts are a test change (`TC-138-n`).

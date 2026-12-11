# 132 - Version tests hard-code `0.1.0-dev`

- Status: in-progress
- Difficulty: easy
- Task: none
- Requested by: cleanup 116 (bug found in review)
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/132-version-tests-follow-cargo
- Merge into: dev
- Needs: none
- Related: 116
- Decision: none
- Version impact: none

## Goal

MSpice#115 R4: a release changes only `[workspace.package] version`. Two
tests still compare with the literal `0.1.0-dev`:
`crates/mspice-core/tests/core_version.rs` (`version() == "0.1.0-dev"`) and
`crates/mspice-cli/tests/version.rs` (`MSpice 0.1.0-dev`). A release (drop
`-dev`) fails both. Found by cleanup 116 (review of MSpice#115).

## Requirements

- R1: Both tests compare with the Cargo version (`env!("CARGO_PKG_VERSION")`)
  and still check the form (`MSpice <x.y.z[-pre]>`). Test change with a
  `TC-132-n` row.

## Edge cases and errors

- Positive: tests pass with `0.1.0-dev` and with a local `0.1.0` in
  `Cargo.toml`.
- Negative: a wrong text (`MSpice  0.1.0`, other version) fails.

## Affected areas

- `crates/mspice-core/tests/core_version.rs`, `crates/mspice-cli/tests/version.rs`, `docs/TEST_CHANGES.md`.

## Out of scope

- Other behaviour of release process.

## Decisions and assumptions

- 2026-12-11: found by cleanup 116; see `docs/reviews/2026-12-11-116-cleanup.md`.

# 115 - One version source: `Cargo.toml` `0.1.0-dev`, text and JSON from it

- Status: in-progress
- Difficulty: easy (one constant, docs, release step)
- Task: none
- Requested by: Henry
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/115-version-from-cargo
- Merge into: dev
- Needs: none (020 done)
- Related: 020 (version API), 077 (package scripts, `docs/RELEASING.md`)
- Decision: none
- Version impact: Z

## Goal

Henry, 2026-12-11, review of 020: the fixed text `0.1.0-dev` in
`version.rs` is a second version source, and `--version --json` reports a
dev build as `0.1.0`. One source: `Cargo.toml`. A release changes only
`Cargo.toml`.

## Requirements

- R1: `[workspace.package] version = "0.1.0-dev"` in `Cargo.toml`.
- R2: `mspice --version` prints `MSpice <CARGO_PKG_VERSION>`; `version()`
  returns `CARGO_PKG_VERSION`. No other hard-coded version text in code.
- R3: `mspice --version --json` field `version` and the run report field
  `mspice` equal the same value (`0.1.0-dev` on `dev`).
- R4: `docs/api/VERSION.md`, `docs/RELEASING.md`: release step drops `-dev`
  in `Cargo.toml` only; after the release `dev` gets the next `-dev`.

## Edge cases and errors

- Release build (`version = "0.1.0"`): text `MSpice 0.1.0`, JSON `0.1.0`.
- `scripts/package.sh` tag check uses the same value (unchanged code).

## Affected areas

- `Cargo.toml`, `Cargo.lock`, `crates/mspice-core/src/version.rs`, docs.

## Out of scope

- Version numbers of other repositories.

## Decisions and assumptions

- 2026-12-11: Henry's order (review of 020); other 020 assumptions
  confirmed by him.

# 115 - Summary

## Result

- `Cargo.toml` `[workspace.package] version = "0.1.0-dev"`; `version()` returns
  `PACKAGE_VERSION` (`CARGO_PKG_VERSION`). Text `LoHuWiKa 0.1.0-dev` and JSON
  `"version":"0.1.0-dev"` from one source (R1-R3).
- `docs/RELEASING.md`: release drops `-dev` in `Cargo.toml` only, `dev` then
  gets the next `-dev` (R4). `docs/api/VERSION.md`: examples show the release.

## Tests

- `lohuwika-core`, `lohuwika-cli`: 349 passed. Existing `0.1.0-dev` expectations
  unchanged (now derived).

## Test changes

- TC-115-1: `c8_c9_rpc_examples_follow_the_rule` compares the doc examples
  with the build version without `-dev` (`docs/TEST_CHANGES.md`). Proof: doc
  version `0.2.0`/`0.1.1`: the test fails.

## Decisions

- 2026-12-11: doc examples keep the release form `0.1.0` and the test drops
  `-dev`, so a (patch) release changes only `Cargo.toml` as Henry asked.
  Minor/major releases update the examples anyway (new numbers).

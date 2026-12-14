# 132 - Summary

## Result

- `version_string` (`lohuwika-core`) and `c3_plain_version_unchanged`
  (`lohuwika-cli`) compare with `env!("CARGO_PKG_VERSION")` instead of the
  literal `0.1.0-dev`, and check the form `x.y.z[-pre]` (R1). The CLI test
  also checks `CARGO_PKG_VERSION` equals `[workspace.package] version`.
- New negative tests: `version_form_rejects_wrong_texts`,
  `c3_wrong_version_lines_fail` (`LoHuWiKa  0.1.0`, other version, `-dev` vs
  release, missing newline, `0.1`, `0.1.0-`: exact texts).

## Tests

- `cargo test --release -p lohuwika-core --test core_version`: 3 passed;
  `-p lohuwika-cli --test version`: 11 passed. Same with a local `0.1.0` in
  `Cargo.toml` (not committed).
- Full run after merging `dev` (62904d0):
  `cargo test --workspace --release --locked --no-fail-fast`: 1182 passed,
  2 failed, 8 ignored; the 2 failures were `lohuwika-core` doc tests with
  `No space left on device` in `/tmp` (shared RAM disk); rerun
  `cargo test --release -p lohuwika-core --doc` with another `TMPDIR`: 27 passed.
- `cargo fmt --all --check` ok; clippy 1.100 (Docker) `-D warnings`: 0.

## Test changes

- TC-132-1 (`docs/TEST_CHANGES.md`, board).

## Decisions

- 2026-12-11: form checker is a small local function in each test file (no
  new dependency like `semver`, no shared test crate between `lohuwika-core`
  and `lohuwika-cli`).

## Version impact

- none (tests only).

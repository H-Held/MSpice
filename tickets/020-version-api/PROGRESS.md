# 020 - Progress

Updated: 2026-12-11 09:00 UTC

## State

R1 to R5 implemented: `mspice_core::version` (VersionInfo, check_compat, constants), `--version --json`, `docs/api/VERSION.md`, README table, CHANGELOG, INT-14 in progress. Tests C1 to C11 written.

## Next step

Full test run, clippy 1.100, SUMMARY, merge.

## Decisions and assumptions

- 2026-12-11: `version` in JSON = `Cargo.toml` (`0.1.0`, R1/C1), while
  `mspice --version` keeps `MSpice 0.1.0-dev` (R2, byte for byte). Both
  rules from `rd.md`; the texts differ until a release drops `-dev`. Note for
  Henry.
- 2026-12-11: `--version` followed by anything but exactly `--json`: usage
  error `unknown option '<x>'` (starts with `-`) or `unexpected argument
  '<x>'`. Before: `unknown command '--version'` for `--version extra`. No test
  covered the old text; `usage_errors_and_help` unchanged and passing.
- 2026-12-11: `library_format` = new constant `LIBRARY_FORMAT = "0.1"` in
  `mspice_core::version`; `mspice-libformat` (not in Affected areas) keeps its
  own `"0.1"` literal. A test checks `library/library.toml` uses the same value.
- 2026-12-11: JSON-RPC: version check fields `expect_api` and
  `client {name, version}` as top-level request members, like `mspice_api` in
  the response. `expect_api` without `client`: name `client`, version `0.0.0`.
  An invalid version text also gives `-32010`.
- 2026-12-11: `check_compat` reports `(MSpice <Cargo.toml version>)`, the same
  value as `version` in the JSON.
- 2026-12-11: doc examples in `VERSION.md` name MSpice 0.1.0; the test checks
  them against the build, so they change with each release.

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems

None.

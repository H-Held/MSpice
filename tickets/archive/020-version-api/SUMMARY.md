# 020 - Summary

- Result: done. `lohuwika --version --json` (R1), `--version` text unchanged
  (R2), `lohuwika_core::version` with `VersionInfo`, `check_compat`,
  `API_VERSION = "0.1"`, `PROTOCOL_VERSION = 0`, `LIBRARY_FORMAT = "0.1"`,
  `RPC_INCOMPATIBLE = -32010` (R3), spec `docs/api/VERSION.md` with valid and
  invalid example (R4), README compatibility table (R5).
- Merged into: `dev`
- Version impact: Y
- Base commit: `bdc3be1`. Last complete progress: `PROGRESS.md` on the
  ticket branch (`0f757fd`), replaced by this summary.

## Decisions and assumptions

- 2026-12-11: `version` in JSON = `Cargo.toml` (`0.1.0`, R1/C1), while
  `lohuwika --version` keeps `LoHuWiKa 0.1.0-dev` (R2, byte for byte). Both
  rules from `rd.md`; the texts differ until a release drops `-dev`. Note for
  Henry.
- 2026-12-11: `--version` followed by anything but exactly `--json`: usage
  error `unknown option '<x>'` (starts with `-`) or `unexpected argument
  '<x>'`. Before: `unknown command '--version'` for `--version extra`. No test
  covered the old text; `usage_errors_and_help` unchanged and passing.
- 2026-12-11: `library_format` = new constant `LIBRARY_FORMAT = "0.1"` in
  `lohuwika_core::version`; `lohuwika-libformat` (not in Affected areas) keeps its
  own `"0.1"` literal. A test checks `library/library.toml` uses the same value.
- 2026-12-11: JSON-RPC: version check fields `expect_api` and
  `client {name, version}` as top-level request members, like `lohuwika_api` in
  the response. `expect_api` without `client`: name `client`, version `0.0.0`.
  An invalid version text also gives `-32010`.
- 2026-12-11: `check_compat` reports `(LoHuWiKa <Cargo.toml version>)`, the same
  value as `version` in the JSON.
- 2026-12-11: doc examples in `VERSION.md` name LoHuWiKa 0.1.0; the test checks
  them against the build, so they change with each release.

## Rejected approaches

- `version` in the JSON from `version()` (`0.1.0-dev`): R1 and C1 ask for
  the `Cargo.toml` version.
- Change `--version` to the `Cargo.toml` version: R2 keeps it byte for byte.

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | 906 passed, 0 failed, 4 ignored (base 887; 19 new: 7 unit, 10 CLI, 2 doc tests) |
| `cargo fmt --all --check` | pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker) | pass |

Checks: C1 `c1_version_json_fields`, C2 `c2_json_alone_is_an_unknown_command`,
C3 `c3_plain_version_unchanged`, C4 `c4_other_arguments_after_version_are_usage_errors`,
C5 to C7c unit tests in `lohuwika-core/src/version.rs`, C8/C9
`c8_c9_rpc_examples_follow_the_rule`, `c9_rule_details`, C10
`c10_api_version_defined_once`, C11 `c11_readme_shows_the_api`.
`usage_errors_and_help` unchanged and passing. Not verified locally: Windows
(CI), `cargo deny` (no new dependency).

## Test changes

None. Existing test files unchanged; new file `lohuwika-cli/tests/version.rs`.

## Open points

- Henry 2026-12-11 (his answer): other assumptions confirmed; `0.1.0-dev`
  text next to `0.1.0` JSON not accepted (two version sources) -> 115.
- JSON-RPC server code: INT-14 (no ticket yet).

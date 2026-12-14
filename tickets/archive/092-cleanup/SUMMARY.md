# 092 - Summary

- Result: done. Review of 055, 056, 050, 077, 051: 21 findings, 8 refactors
  without behaviour change, 3 new Rust tests and 2 new self-test cases; 1 bug
  in new ticket 093.
- Merged into: `dev`
- Version impact: none
- Base commit: `ef9e294`. Last complete progress: `PROGRESS.md` on the
  ticket branch (`fb2f1f1`), replaced by this summary.

## Findings

| # | File | Kind | Finding | Result |
|---|---|---|---|---|
| R1 | `lohuwika-cli/src/report.rs` | bug | `diagnostic()` takes any message `E<4 digits>:` as a code: a VCVS named `E1234` gets code `E1234` instead of `E1012` | kept: not reachable; element names are lower-cased before the message (`e1234: gain missing` -> `E1012`), checked with the binary |
| R2 | `lohuwika-cli/src/report.rs` | bug | `diagnostic()` slices `m[1..5]` by bytes: a message starting `E123ä` panics (no char boundary) | kept: not reachable, same reason as R1 (`e123ä: gain missing` -> `E1012`); next cleanup: a byte compare would be safer |
| R3 | `lohuwika-cli/src/measure_cmd.rs` | duplication | `number()` only wraps `num()` | fixed: `num` `pub(crate)` |
| R4 | `measure_cmd.rs`, `report.rs` | duplication | value text (`undefined` or number) built twice | fixed: `value_text` |
| R5 | `lohuwika-cli/src/report.rs` | duplication | JUnit `<testcase>` line written three times | fixed: `testcase()`; new unit test pins the exact text, passed on the old code too |
| R6 | `lohuwika-cli/src/lib.rs` | duplication | `RunOutcome` with `EXIT_INPUT` and no outcomes built by hand next to `RunOutcome::error` | fixed: `RunOutcome::failed` |
| R7 | `lohuwika-cli/src/report.rs` | other | status kept as text and compared with `"error"` | kept: three values, local, an enum adds code for no gain |
| R8 | report tests | missing test | `--report` without file: message not asserted; JUnit `time` format | fixed: 2 new tests |
| R9 | `lohuwika-cli/tests/report.rs` | duplication | `xml()` parses, callers parse again | kept: `Document` borrows the text; a helper needs a closure, gain small |
| R10 | `lohuwika-cli/tests/report.rs` | naming | `no_report_without_the_option_...` only tests the usage error | kept: renaming a test is a test change |
| S1 | `scripts/ci-action.sh` | bug | report name `basename "${n%.*}"`: a netlist without extension in a dotted directory (`a.b/net`) is named `a` | new ticket 093 |
| S2 | `scripts/ci-action.sh` | duplication | report name computed twice | fixed: `report_name()` |
| S3 | `examples/ci/selftest.sh` | missing test | duplicate netlist names; empty `netlists` input | fixed: 2 self-test cases |
| P1 | `scripts/package.sh` | other | `grep -v "  $asset\$"`: dots of the asset name are regex wildcards | kept: only removes lines of names differing in a dot position; no such asset |
| P2 | `scripts/package.ps1` | other | exit codes of `git status` and `git ls-files` not checked | kept: `package.sh` behaves the same under `set -e` only for `git status`; a change is behaviour, note for review |
| P3 | `lohuwika-cli/tests/package.rs` | missing test | missing `LICENSE` stops; missing `NOTICE` is allowed | fixed: 1 new test |
| P4 | `ci_action.rs`, `package.rs` | duplication | same `ROOT` constant and same doc reader (`doc()`, `releasing()`) | fixed: `support::ROOT`, `support::repo_doc` |
| P5 | `ci_action.rs`, `package.rs` | duplicate test | both `c11_*` test `broken_links` on another doc | kept: each is the C11 of its own ticket |
| E1 | `lohuwika-core/src/sim/circuit/mod.rs` | duplication | NMOS and PMOS parameter check identical | fixed: `mos_params_ok` |
| E2 | `lohuwika-core/src/sim/circuit/mod.rs` | duplication | `x > 0.0 && x.is_finite()` repeated per parameter | fixed: `positive()` in the checks of 050 (diode, NMOS, PMOS, LED curve); R, C, L checks left (not touched by the 5 tickets) |
| E3 | `lohuwika-core/src/sim/circuit/transient.rs` | other | 051 test sets `fn_ = None` by index `devices.len() - 2` | kept: no public way to build a `Bi` without function; the index is the device just added before the inductor |

No duplicate tests merged or removed.

## Tests

| Command | Result |
|---|---|
| base `ef9e294`: `cargo test --workspace --release --locked --no-fail-fast` | 884 passed, 0 failed, 4 ignored |
| `cargo test --workspace --release --locked --no-fail-fast` | 887 passed, 0 failed, 4 ignored (3 new tests) |
| `bash examples/ci/selftest.sh target/release/lohuwika` (in `c1_to_c5_action_selftest`) | selftest ok (2 new cases) |
| `cargo fmt --all --check` | pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker `rust:1.100-slim-bookworm`) | pass |

Not verified locally: Windows (`package.ps1` path of the new licence test,
clippy for `x86_64-pc-windows-gnu`); CI on the merge covers Windows.

The new JUnit unit test `junit_text_of_checks_and_of_an_error` passed on the
old `report.rs` before the refactor too: same output.

Negative tests of 055, 056, 050, 077, 051 pass unchanged (same codes and
texts). No expected value, tolerance, skip or golden file changed.

## Test changes

None (no test merged or removed). Test helpers moved: `ROOT` and the doc
reader of `ci_action.rs` and `package.rs` into `support` (same paths, same
assertions).

## Skipped files

None: no other ticket was locked.

## For the next cleanup

- Kept items R2 (byte compare in `diagnostic()`), R7, R9, P1, P2, E3.
- R, C, L checks in `circuit/mod.rs` still use `is_nan() || <= 0 || !is_finite()`;
  `positive()` would fit.

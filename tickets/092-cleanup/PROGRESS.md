# 092 - Progress

Updated: 2026-12-11 09:00 UTC

## State

Review done, refactors and new tests committed (`17ce031`). Bug ticket 093 created.

## Next step

Full test run, clippy, then SUMMARY and merge.

## Findings

| # | File | Kind | Finding | Result |
|---|---|---|---|---|
| R1 | `mspice-cli/src/report.rs` | bug | `diagnostic()` takes any message `E<4 digits>:` as a code: a VCVS named `E1234` gets code `E1234` instead of `E1012` | kept: not reachable; element names are lower-cased before the message (`e1234: gain missing` -> `E1012`), checked with the binary |
| R2 | `mspice-cli/src/report.rs` | bug | `diagnostic()` slices `m[1..5]` by bytes: a message starting `E123ä` panics (no char boundary) | kept: not reachable, same reason as R1 (`e123ä: gain missing` -> `E1012`); next cleanup: a byte compare would be safer |
| R3 | `mspice-cli/src/measure_cmd.rs` | duplication | `number()` only wraps `num()` | fixed: `num` `pub(crate)` |
| R4 | `measure_cmd.rs`, `report.rs` | duplication | value text (`undefined` or number) built twice | fixed: `value_text` |
| R5 | `mspice-cli/src/report.rs` | duplication | JUnit `<testcase>` line written three times | fixed: `testcase()`; new unit test pins the exact text, passed on the old code too |
| R6 | `mspice-cli/src/lib.rs` | duplication | `RunOutcome` with `EXIT_INPUT` and no outcomes built by hand next to `RunOutcome::error` | fixed: `RunOutcome::failed` |
| R7 | `mspice-cli/src/report.rs` | other | status kept as text and compared with `"error"` | kept: three values, local, an enum adds code for no gain |
| R8 | report tests | missing test | `--report` without file: message not asserted; JUnit `time` format | fixed: 2 new tests |
| R9 | `mspice-cli/tests/report.rs` | duplication | `xml()` parses, callers parse again | kept: `Document` borrows the text; a helper needs a closure, gain small |
| R10 | `mspice-cli/tests/report.rs` | naming | `no_report_without_the_option_...` only tests the usage error | kept: renaming a test is a test change |
| S1 | `scripts/ci-action.sh` | bug | report name `basename "${n%.*}"`: a netlist without extension in a dotted directory (`a.b/net`) is named `a` | new ticket 093 |
| S2 | `scripts/ci-action.sh` | duplication | report name computed twice | fixed: `report_name()` |
| S3 | `examples/ci/selftest.sh` | missing test | duplicate netlist names; empty `netlists` input | fixed: 2 self-test cases |
| P1 | `scripts/package.sh` | other | `grep -v "  $asset\$"`: dots of the asset name are regex wildcards | kept: only removes lines of names differing in a dot position; no such asset |
| P2 | `scripts/package.ps1` | other | exit codes of `git status` and `git ls-files` not checked | kept: `package.sh` behaves the same under `set -e` only for `git status`; a change is behaviour, note for review |
| P3 | `mspice-cli/tests/package.rs` | missing test | missing `LICENSE` stops; missing `NOTICE` is allowed | fixed: 1 new test |
| P4 | `ci_action.rs`, `package.rs` | duplication | same `ROOT` constant and same doc reader (`doc()`, `releasing()`) | fixed: `support::ROOT`, `support::repo_doc` |
| P5 | `ci_action.rs`, `package.rs` | duplicate test | both `c11_*` test `broken_links` on another doc | kept: each is the C11 of its own ticket |
| E1 | `mspice-core/src/sim/circuit/mod.rs` | duplication | NMOS and PMOS parameter check identical | fixed: `mos_params_ok` |
| E2 | `mspice-core/src/sim/circuit/mod.rs` | duplication | `x > 0.0 && x.is_finite()` repeated per parameter | fixed: `positive()` in the checks of 050 (diode, NMOS, PMOS, LED curve); R, C, L checks left (not touched by the 5 tickets) |
| E3 | `mspice-core/src/sim/circuit/transient.rs` | other | 051 test sets `fn_ = None` by index `devices.len() - 2` | kept: no public way to build a `Bi` without function; the index is the device just added before the inductor |

## Decisions and assumptions

- 2026-12-11: scope = files changed by the 5 merges, plus code they call.

## Tests

| Command | Result (summary line) |
|---|---|
| base `ef9e294`: `cargo test --workspace --release --locked --no-fail-fast` | 884 passed, 0 failed, 4 ignored |

## Test changes

None.

## Open problems

None.

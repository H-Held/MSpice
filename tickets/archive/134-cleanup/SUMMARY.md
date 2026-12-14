# 134 - Summary

- Result: done. Review of 129, 125, 124, 118, 117, 127, 128, 119 (and 137,
  same code): 22 findings, 6 fixed without behaviour change, 0 bugs (no new
  ticket), 16 kept with reason. Report with all findings:
  `docs/reviews/2026-12-14-134-cleanup.md`.
- Merged into: `dev` (by the main session)
- Version impact: none (CHANGELOG entry `(Z)`: internal only)
- Base commit: `c88c280`.

## Findings

Full table (file, kind, result for each of F1 to F22): review report.

| # | File | Kind | Result |
|---|---|---|---|
| F1 | `lohuwika-core/src/sim/circuit/transient.rs` `run` | duplication | fixed: one device loop for `next_event` and `step_limit` (116 I8) |
| F2 | `transient.rs` | naming | fixed: `FIXED_MIN_STEP` (1e-9 of 117/119) |
| F3 | `transient.rs` `behaviour_jump` | other | fixed: `JumpBuf` once per run, no 3 `Vec` per call |
| F7 | `lohuwika-cli/src/lib.rs` | other | fixed: module doc lists `mech modal`, `route` (116 P5) |
| F10 | `lohuwika-spice/src/fault.rs`, `import/interference.rs`, `import/mod.rs` | duplication | fixed: level defaults as shared constants |
| F11 | `lohuwika-core/src/sim/circuit/interference.rs` | other | fixed: `eft_pulse_start` doc |
| F4 to F6, F8, F9, F12 to F22 | see report | dead code, unclear structure, naming, duplication, duplicate test, missing test, other | kept, reason in the report |

New bug tickets: none. F6 (absolute B-jump threshold) checked by experiment:
not a bug (below it `abstol` decides in adaptive mode too).

## eval.md checks

| # | Result |
|---|---|
| C1 | pass: 22 findings, each with file, kind, result |
| C2 | pass: changed files `transient.rs`, `interference.rs` (core), `fault.rs`, `import/interference.rs`, `import/mod.rs`, `lohuwika-cli/src/lib.rs` all have findings; plus CHANGELOG, review report, ticket files |
| C3 | pass: see Tests |
| C4 | pass: negative tests of the 8 tickets unchanged and pass (`max_steps`, `step_limit`, `fixed_step_ramp` C4, `interference` E1341, `robust`, `interrupt`, route) |
| C5 | pass: no behaviour change (outputs byte-identical, report "Benchmarks"); no bug finding |
| C6 | pass: no test merged or removed, no `Test-Change` trailer needed |
| C7 | pass: `git diff c88c280..HEAD` changes no test file, expectation, tolerance, skip or golden file |
| C8 | pass: only locks on `dev` are 133 and 134; no file of 133's tickets edited |

## Tests

| Command | Result |
|---|---|
| base `c88c280`: `cargo test --workspace --release --locked --no-fail-fast` | 1256 passed, 0 failed, 8 ignored |
| branch `b86d103`: `cargo test --workspace --release --locked --no-fail-fast` (includes `speed_medium`, golden) | 1256 passed, 0 failed, 8 ignored (same as base) |
| `cargo fmt --all --check` | pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker) | pass |

Local toolchain is Rust 1.97 (pinned 1.100): local clippy fails on existing
`lohuwika-libformat/src/part/params.rs:308` (`manual_range_contains`), not
this change; clippy 1.100 passes. Not verified: Windows, macOS (CI).

## Test changes

None.

## Skipped files

Files of parallel cleanup 133 (tickets 126, 130), for the next cleanup:
`crates/lohuwika-cli/src/pdf_report/mod.rs` (F9),
`crates/lohuwika-cli/tests/support/mod.rs` (F12),
`crates/lohuwika-route/src/grid.rs` (F21, no change needed).

## Decisions

- 2026-12-14: no edit of files changed by 133's tickets (121, 123, 120, 122,
  132, 126, 130, 131), also `docs/TEST_CHANGES.md`; so no test merge here.
- 2026-12-14: F1 only where `smin` keeps `dt` bit-identical (min is exact,
  NaN handled as before); checked by byte-identical outputs and golden tests.
- 2026-12-14: no speed claim for F1/F3: benchmark run stopped (machine
  load); recorded as cleanup, not as speedup.
- 2026-12-14: `transient.rs` loop restructure (F5) left for ticket 029.
- 2026-12-14: rd.md status `done` on the branch; archive, INDEX, board and
  lock at the merge by the main session.

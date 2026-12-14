# 133 - Summary

- Result: done. Review of 121, 123, 120, 122, 132, 126, 130, 131: 17
  findings, 4 fixed without behaviour change, 2 bugs in new tickets 138 and
  139, 11 kept with reason. Report with full table:
  `docs/reviews/2026-12-14-133-cleanup.md`.
- Merged into: `dev` (by the main session)
- Version impact: none (CHANGELOG entry `(Z)`: cleanup only)
- Base commit: `c88c280`. Last complete `PROGRESS.md`: `fe9917e`.

## Findings

| # | File | Kind | Result |
|---|---|---|---|
| A1 | `lohuwika-cli/tests/mech_cli.rs` | duplication | fixed: `support::validate_schema` |
| A2 | `lohuwika-trace/tests/trace_log.rs`, `mech_cli.rs` | duplication | kept, TC-121 comments stay at each skip |
| B1 | `lohuwika-cli/tests/protocol_uart.rs` | unclear structure | fixed |
| B2 | `protocol_uart.rs` | other | kept, parser reads only DRAFT 11.5 |
| C1 | `lohuwika-spice/src/import/elements.rs` | other (speed) | kept, only with series R, not hot |
| C2 | `elements.rs` | duplication | kept, two sites, other node order |
| C3 | `lohuwika-spice/tests/series_resistance.rs` | missing test | kept, NaN/inf; note for next import ticket |
| E1 | `lohuwika-cli/tests/version.rs`, `lohuwika-core/tests/core_version.rs` | bug | new ticket 138 |
| E2 | `version.rs` | other | kept, second compare is the form check |
| F1 | `lohuwika-route/src/router.rs` | other | fixed: doc wrapped |
| F2 | `router.rs` `PANIC_WORKER` | other | kept, public API |
| F3 | `lohuwika-route/src/model.rs` | bug | new ticket 139 (seen) |
| F4 | `lohuwika-route/src/lib.rs` | duplication | kept, file in parallel cleanup 134 |
| F5 | `lohuwika-route/src/grid.rs` | unclear structure | kept, file in parallel cleanup 134 |
| G1 | `lohuwika-cli/src/pdf_report/mod.rs` | duplication | kept, file in parallel cleanup 134 |
| H1 | `lohuwika-libformat/src/part/inductor.rs` | naming | fixed: enum `XMin` |
| H2 | `lohuwika-core/tests/inductor_types.rs` | duplicate test | kept, not the same check |

122 (docs): no finding.

## Eval checks

| # | Result |
|---|---|
| C1 | pass: table above and in the report, file, kind, result per finding |
| C2 | pass: changed files = A1, B1, F1, H1 files, `support/mod.rs` (A1 doc), tickets, report, CHANGELOG |
| C3 | pass: see Tests |
| C4 | pass: negative tests of the 8 tickets unchanged and pass (full run) |
| C5 | pass: refactors only; bugs E1, F3 in tickets 138, 139 |
| C6 | pass: no test merged or removed, no `Test-Change` needed |
| C7 | pass: no expectation, tolerance, skip or golden file changed |
| C8 | pass: no file of 134's tickets edited (only one CHANGELOG line) |

## Tests

| Command | Result |
|---|---|
| base `c88c280`: `cargo test --workspace --release --locked --no-fail-fast` | 1256 passed, 0 failed, 8 ignored |
| branch: same command (all time classes, golden tests) | 1256 passed, 0 failed, 8 ignored |
| `cargo fmt --all --check` | pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker, pinned) | pass |
| same, local Rust 1.97 | 1 error `manual_range_contains` in `lohuwika-libformat/src/part/params.rs` (untouched, older lint set) |
| `cargo run --release --locked -p lohuwika-libcheck -- check --deny-warnings library/` | 35 files, 0 errors, 0 warnings |
| `cargo deny check` | advisories ok, bans ok, licenses ok, sources ok |

Local toolchain 1.97.0 differs from pinned 1.100.0 (CI). Not verified:
Windows, macOS (CI).

## Test changes

None.

## Skipped files

Changed by tickets of parallel cleanup 134: `lohuwika-route/src/lib.rs` (F4),
`lohuwika-route/src/grid.rs` (F5), `lohuwika-route/tests/route.rs`,
`lohuwika-cli/src/pdf_report/mod.rs` (G1), `lohuwika-cli/src/route_cmd.rs`,
`lohuwika-cli/src/lib.rs`. For the next cleanup.

## Decisions

- 2026-12-14: review done alone (8 small tickets); bug F3 reproduced with the
  base release binary (65, 64, 63 copper layers).
- 2026-12-14: A2 kept: WORKFLOW wants the test-change comment at the test.
- 2026-12-14: ticket folder not archived on the branch; main session merges
  and archives (as 116).

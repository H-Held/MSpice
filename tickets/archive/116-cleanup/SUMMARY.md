# 116 - Summary

- Result: done. Review of 095, 115, 104, 096, 097, 100, 103, 107, 109: 62
  findings, 15 fixed without behaviour change, 13 bugs in 9 new tickets
  (124 to 132), the rest kept with reason. Report with all findings:
  `docs/reviews/2026-12-11-116-cleanup.md`.
- Merged into: `dev` (by the main session)
- Version impact: none (CHANGELOG entry `(Z)`: speed only)
- Base commit: `56d8d44`.

## Findings

Full table (file, kind, result for every finding):
`docs/reviews/2026-12-11-116-cleanup.md`. Fixed:

| # | File | Kind | Result |
|---|---|---|---|
| R1 | `lohuwika-route/src/router.rs` `search` | speed | A* estimate only for improving steps |
| R2 | `router.rs` batch commit | speed | no conflict count for the first result (never read) |
| R3 | `lohuwika-route/src/check.rs` `violations` | speed | default clearance and keepout polygons once |
| R4 | `router.rs` | naming | `r.via_drill + h2h` |
| M1, M2 | `lohuwika-layout/src/mech/eigen.rs` | speed | slices instead of indices; buffers once |
| M3, M4 | `eigen.rs` | other, unclear structure | `NotDefinite` doc; `JACOBI_SWEEPS` |
| M5 | `mech/mod.rs` | duplication | `file_name()` |
| L1, L2, L3 | `lohuwika-core/src/magnetics.rs` | speed, naming | one segment search per flux; bead notice text once; `short` doc |
| L5 | `lohuwika-libformat/src/part/inductor.rs` | dead code | table node bound once |
| I4 | `lohuwika-spice/src/import/interference.rs` | naming | EFT constants imported |
| P1 | `lohuwika-cli/src/pdf_report/mod.rs` | bug | wrong Ctrl+C comment corrected; bug itself ticket 124 |
| F5 | `lohuwika-cli/tests/{robust,report}.rs`, `tests/support/mod.rs` | duplication | one schema checker `support::schema_errors` |

New bug tickets: 124 (Ctrl+C one handler), 125 (route margin), 126 (route
extreme input), 127 (robust drift label and functions), 128 (EFT pulse at
breakpoint), 129 (telegraph size limit), 130 (report empty `--checks`),
131 (bead 0 Hz), 132 (version tests hard-code `0.1.0-dev`).

## Benchmarks

CPU time, median of 5 interleaved runs, release, loaded shared machine.
Outputs byte-identical.

| Case | Before | After |
|---|---|---|
| `mech modal four.kicad_pcb`, 20 modes, `element_mm = 1.0` | 9.317 s | 5.878 s |
| `route dense.kicad_pcb --threads 1` | 1.021 s | 0.793 s |
| `route four.kicad_pcb --threads 1` | 7.132 s | 5.888 s |
| `inductor_types` tests | 0.185 s | 0.176 s (noise) |

## Skipped files

Areas of tickets 117 to 123 (ready, not locked at review time, may be
locked any time): `transient.rs` (I8, L10), `lohuwika-cli/src/lib.rs` and help
(P4, P5), `tests/mech_cli.rs` (third schema checker). For the next cleanup.

## Tests

| Command | Result |
|---|---|
| base `56d8d44`: `cargo test --workspace --release --locked --no-fail-fast` | 1176 passed, 0 failed, 8 ignored |
| branch: `cargo test --workspace --release --locked --no-fail-fast` | 1176 passed, 0 failed, 8 ignored (same as base) |
| `cargo fmt --all --check` | pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker) | pass |

Negative tests of the 9 tickets: unchanged files except `robust.rs` and
`report.rs` (schema helper moved; same assertions); all pass with the same
codes and messages.

## Test changes

None. No expectation, tolerance, skip or golden file changed; no test merged
or removed (only a helper function moved to `tests/support`).

## Decisions

- 2026-12-11: review split over four read-only reviewer agents (route; mech
  and inductors; CLI; interference, robust, protocol, version); every
  finding used here was checked in the code, bugs marked "seen" were run.
- 2026-12-11: benchmarks with CPU time instead of wall time: wall time
  varied up to 2x under the shared load; CPU time varied about 10 %.
- 2026-12-11: route speedups only where results stay bit-identical
  (compared board files and logs of three fixtures); larger route
  refactors (R14) left for 108, which changes the same files.
- 2026-12-11: no change in the areas of 117 to 123 although none was locked:
  they are `ready` and may start any time (R5 of the ticket).
- 2026-12-11: related bugs grouped per area into one ticket (126: three
  route input faults; 127: two drift faults) to keep the board short.
- 2026-12-11: ticket folder not archived on the branch: the main session
  merges (new merge rule of the evening); archive, INDEX and BOARD row at
  the merge.

# 203 - Summary

- Result: done. Review of 008, 163, 062, 063, 193 (and K2, K6 left by cleanup 184):
  31 findings, 18 fixed, 7 bugs as new tickets, 4 kept with reason (and K2, K6 fixed).
  Full list: [docs/reviews/2026-12-18-203-cleanup.md](../../../docs/reviews/2026-12-18-203-cleanup.md).
- Bugs as new tickets: **204** (solver team: a core that failed is counted twice, use after
  free with 3+ cores after a core panicked; panic text lost), **205** (compiled solver
  shortens the operating point step also after a singular matrix or source check), **206**
  (`.step` run count overflows to 0 runs; dec/oct count text), **207** (`.step` in an include
  next to one in the netlist; failed CSV write of a run without message).
- Kept: A3 (level-0 part programs built but never run: skipping changes when `plan` gives
  `None`), D3 (lane offsets as sums: ticket 192 adds lanes there), N1 (`Leds::k`, same names
  as `Junctions`), C7 part (`StepError` for `.tol`: public API).
- Skipped: nothing (no other ticket locked).
- Merged into: `dev`
- Version impact: none (internal only, docs)
- Last complete progress: none, work done in one session.
- Base commit: `374b910`.

## eval.md checks

| # | Result |
|---|---|
| C1 | pass: findings table with file, kind and result in the review file |
| C2 | pass: every changed file belongs to a finding (team.rs, run.rs, mod.rs, settings.rs: A3-A7, A9, C1b, C2b, D2; magnetics.rs: D1, T2; measure_cmd.rs: C5; step_cmd.rs, lib.rs: C6, C7, K2; cache.rs: K2; tolerance.rs, step.rs: C8; tolerance.md: C9; tests: A8, T1, C10, K6) |
| C3 | pass: all commands of docs/TESTING.md (below) |
| C4 | pass: the negative tests of the 5 tickets unchanged and green (`step.rs`, `tolerance.rs`, `threads.rs`, `compiled_*`) |
| C5 | pass: suite50 `same` against `e1cb241` 50 of 50, default and `--threads 1`; every bug finding has its ticket |
| C6 | pass: no test merged or removed (only new tests) |
| C7 | pass: no expected value, tolerance, skip or golden file changed |
| C8 | pass: no ticket locked besides 203 |

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | 1724 passed, 0 failed, 14 ignored |
| `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` (Rust 1.100) | pass |
| `cargo deny check` | advisories, bans, licenses, sources ok |
| `cargo run --release --locked -p lohuwika-libcheck -- check --deny-warnings library/` | 39 files, 0 errors, 0 warnings |

New tests: `junctions_and_charges_give_the_same_bits_on_every_core_count` (A8),
`pnp_early_effect_runs_compiled_within_the_limit` (T1),
`flux_and_inductance_match_the_single_calls` (T2), `step_with_library_parts`,
`step_without_tran_fails`, `library_parts_are_not_toleranced`,
`tolerance_without_tran_fails`, `gauss_tolerance` (C10),
`eviction_removes_the_entry_used_longest_ago` (K6).

## Test changes

None.

## For the next cleanup

- A3 and D3 together with 192 (compiled code lanes).

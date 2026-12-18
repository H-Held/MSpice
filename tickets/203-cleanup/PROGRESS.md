# 203 - Progress

## Review findings (2026-12-18)

Review of 008 (`8236033`), 163 (`a0d8414`, `0b206a1`, `f2b572c`), 062 (`71234ab`),
063 (`86e0160`), 193 (`e1cb241`). Bugs are not fixed here: each becomes a new ticket.

| # | File | Kind | Finding | Result |
|---|---|---|---|---|
| A1 | `compiled/team.rs` `Guard`, worker loop | bug | a worker that finished its job and then panics in `wait` after another core failed counts itself twice in `finished`; `settle` returns while a third core still works in the frame memory (use after free, 3+ cores, only after a core failed) | new ticket 204 |
| A2 | `compiled/team.rs` `run_guarded` | bug | every panic in the team path, also of the leader, becomes `worker thread failed`, payload lost; on one core the same bug panics | new ticket 204 (message change) |
| A3 | `compiled/team.rs` `plan` | dead code | parts and middle programs of level 0 (CONST) are built and never run; `pays`/`shared` of CONST and ITER never read | kept: skipping the build changes the case where a level-0 part fails `make` (plan gives `None` today); comment reworded |
| A4 | `team.rs`, `run.rs` | duplication | all-null `Frame` literal 4 times | fixed: `Frame::EMPTY` |
| A5 | `team.rs` `SendPart` | unclear structure | round counter carried as tuple field, always 0 | fixed |
| A6 | `team.rs` `Places` | wrong doc | fields described wrongly (no charge count) | fixed |
| A7 | `compiled/mod.rs` `cores`, `settings.rs` `threads` | stale doc | 193 rule not mentioned | fixed |
| A8 | tests | missing test | no bit identity test across core counts with junctions/BJTs (`Job::Solved` move, `Job::Charges`) | fixed: new test |
| A9 | `team.rs` `moved` | doc | bit order holds only for non-negative values | fixed |
| B1 | `compiled/run.rs` `continuation` | bug | operating point step shortened after any failed `step()` (singular matrix, source check), the general solver only after Newton failure | new ticket 205 |
| D1 | `magnetics.rs` | duplication | `flux_and_inductance` repeats `flux`; comment in the wrong function | fixed |
| D2 | `compiled/run.rs` | duplication | switch hysteresis rule written three times | fixed: `Switch::wants`, `Switch::level` |
| D3 | `compiled/mod.rs` | unclear structure | lane offsets as inline sums (10 places) | kept: ticket 192 adds lanes in the same code; named bases belong there |
| C1b | `compiled/mod.rs` `Switch::delay` | wrong doc | order is to low, to high | fixed |
| C2b | `compiled/run.rs` | misplaced comment | breakpoint comment above the driver loop | fixed |
| T1 | tests | missing test | Early effect of PNP not compared with the general solver | fixed: new test |
| T2 | tests | missing test | `flux_and_inductance` against `flux`/`inductance` for negative currents and below the first point | fixed: new test |
| N1 | `devices.rs` `Leds` | naming | field `k` (cathode) vs `k` of the curve | kept: same names as `Junctions` |
| C1 | `netlist/step.rs` run count | bug | product of the line counts wraps (2^159 gives 0 runs, exit 0); `1 1e31 1` gives E1053 instead of E1050 | new ticket 206 |
| C2 | `netlist/step.rs` `logarithmic` | bug | E1050 text names 10001 instead of the real count for dec/oct | new ticket 206 |
| C3 | `netlist/step.rs` | bug | `.step` in an include with one in the main file: a sweep dimension, every step fails | new ticket 207 |
| C4 | `step_cmd.rs` | error swallowed | missing slot gives an empty successful run (unreachable); failed CSV write gives no message | new ticket 207 |
| C5 | `measure_cmd.rs` | duplication | table writer three times | fixed: `write_table` |
| C6 | `step_cmd.rs` | unclear structure | mode compared as text `label() == "step"`; `unreachable!` on the wrong `Vary` | fixed |
| C7 | `tolerance.rs`, `step_cmd.rs` | naming | `.tol` uses `StepError` (public API, kept); `refused` doc; `Steps` for tolerance runs | doc fixed, `Steps` renamed `Runs`; `StepError` kept (public API) |
| C8 | `tolerance.rs`, `step.rs` | wrong comment | draw count per run; 1e-9 of one increment | fixed |
| C9 | `docs/api/tolerance.md` | docs incomplete | `--seed` error, last line after failed runs, library parts | fixed |
| C10 | tests | missing test | `--library` with `.step`/`--mc`, no `.tran`, `dist=gauss` | fixed: new tests |
| K2 (184) | cli `cache.rs` `file_extra` | duplication | only called `extra` | fixed: `extra` used directly |
| K6 (184) | cli `tests/cache.rs` | missing test | eviction order | fixed: new test `eviction_removes_the_entry_used_longest_ago` |

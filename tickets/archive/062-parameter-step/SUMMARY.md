# 062 - Summary

- Result: done. `.step` (linear, `list`, `dec`, `oct`, up to 3 lines) in `lohuwika run`;
  one full run per step, `--jobs <n>` (default: allowed cores, Henry 2026-12-18) runs steps
  at once with one core each; same bytes for every `n`. Docs: `docs/api/step.md`.
- Merged into: `dev`
- Version impact: Y (new directive, option, error codes; engine API `step_sweep`,
  `flatten_stepped`)
- Last complete progress: none, work done in one session.
- Base commit: `32672f2` (lock on `dev`, 008 merged).

## How

- `lohuwika-spice` `netlist/step.rs`: `step_sweep(deck)` reads the `.step` lines, gives the
  runs (all combinations). `flatten_stepped` sets the stepped global `.param` values before
  the other global parameters are evaluated, so computed parameters follow.
- `lohuwika-cli` `step_cmd.rs`: only a netlist file that contains `.step` is read a second
  time (byte search), so runs without `.step` are unchanged. Steps run on scoped threads
  that take the next step index; results are written in step order at the end.
- Library parts: the library is loaded once (`parts_cmd::load`), each step builds from it.

## Decisions and assumptions

| When | What | Why |
|---|---|---|
| 2026-12-18 | First `.step` line is the outer loop | reading order; LTspice order not checked (assumed) |
| 2026-12-18 | Parameter names in header and progress lower case | all names of the tool are lower case |
| 2026-12-18 | E1053 for syntax, more than 3 lines, a parameter twice, a step without `.tran` | free code in the range E1050 to E1059 of rd.md |
| 2026-12-18 | `.step` in an include file is an error | the second read looks only at the netlist file; silently one run would be wrong |
| 2026-12-18 | Not with `.step`: `--cosim`, `--power`, `--reuse`, `--cache`, `--format bin`, `--op-out`, `--report`, `--thin`, `--timing` (exit 2) | not in rd.md; each needs its own meaning per step |
| 2026-12-18 | Failed step and failed check: exit 1 wins over 3 | an error is worse than a failed check |
| 2026-12-18 | Output is held until all steps ended | step order with any number of jobs; memory: all steps at once |

## eval.md checks

| # | Result |
|---|---|
| C1 | pass: `linear_step_gives_one_run_per_value` (3 steps, `step`, `r` 1000/2000/3000, tau = R C within 1 %) |
| C2 | pass: `list_and_decade_steps` (2 and 5 steps) |
| C3 | pass: `nested_steps_run_every_combination` (2 x 3 = 6) |
| C4 | pass: `checks_count_over_all_steps`: exit 3, `FAIL` in steps 1 and 3 (limits 1.5 to 2.5 ms), `error E1001: 2 of 3 checks failed` |
| C5 | pass: `jobs_do_not_change_the_output` (1, 2, 4, 8 and default: same stdout and stderr) |
| C6, C7, C11 | pass: `step_errors` (texts in docs/api/step.md, no file written) |
| C8 | pass: `a_failing_step_does_not_stop_the_others` (R = 0 in step 2) |
| C9 | pass: `no_step_is_a_plain_run`; suite50 `same` against `32672f2`: 50 of 50 |
| C10 | pass: `checks_count_over_all_steps`, all `PASS`, exit 0 |
| C12, C13 | pass: progress lines in `linear_step_gives_one_run_per_value`, none in `no_step_is_a_plain_run` |

Speed of `--jobs` (i7-9850H, 6 cores / 12 threads, 13 steps of an RC network, 200 ms):
`--jobs 1` 2.31 s, `--jobs 6` 0.64 s, `--jobs 12` 0.57 s (4.1 times), same CSV.

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | 1698 passed, 0 failed, 14 ignored |
| `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` (Rust 1.100) | pass |
| `cargo test --doc -p lohuwika-spice netlist` | 10 passed (`step_sweep`, `flatten_stepped`) |

## Test changes

None (new test file `crates/lohuwika-cli/tests/step.rs`, unit tests in `step.rs`).

## Not verified, open points

- Sharing the planning between steps (Findings of rd.md): not done; each step plans anew.
- Output of all steps is held in memory before writing (large sweeps of long runs).
- `--jobs` with `--threads` above 1 per step: not offered (one core per job).

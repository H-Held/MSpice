# 207 - Summary

- Result: done. `step_sweep` refuses a `.step` line of an include file with E1053
  (`.step: only in the netlist file, not in an include`) before any run, also when the
  netlist file has its own `.step`. A run whose rows cannot be written prints
  `lohuwika: error: step <i>: cannot write its rows` (`run <i>` for `--mc`/`--wc`); a run
  without a result is a failed run (`or_failed`).
- Assumption: writing the rows into memory cannot fail today; C3 is a unit test of
  `collect` with such a run.
- Not changed: a `.step` only in an include (netlist file without `.step`) keeps the
  message of the single run (no code), as before (docs/api/step.md).
- Merged into: `dev`
- Version impact: Z
- Last complete progress: none, work done in one session.
- Base commit: `fdec0da`.

## eval.md checks

| # | Result |
|---|---|
| C1 | pass: `step_in_an_include_next_to_one_in_the_netlist`: one E1053 line, exit 1, no output; before: 4 failed steps |
| C2 | pass: include without `.step` runs both steps |
| C3 | pass: `unwritten_rows_give_a_message` (message, step 2 failed, CSV line `step 2: error`); `a_run_without_a_result_failed` |

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | 1734 passed, 0 failed, 14 ignored |
| `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` (Rust 1.100) | pass |
| suite50 `same` against `94c6900` | 50 of 50 |

## Test changes

None.

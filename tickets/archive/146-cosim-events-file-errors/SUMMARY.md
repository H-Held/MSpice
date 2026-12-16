# 146 - Summary

- Result: done. R1 to R3 met, eval C1 to C5 pass.
- Merged into: `dev` (by the main session)
- Version impact: Z
- Last complete progress: none, work done in one session, code commit `193d82c`.

## Cause

Verified, both as in the ticket:

1. Write errors were dropped in two places: `flush_log` (`run.rs`) during the
   run, and the last flush of the 8 KiB buffer (`cosim_cmd.rs`). With few
   events only the last flush fails.
2. `dead_ps` was written inside `if pin_n`, without a look at its value.

## Fix

- `run.rs`: the first failed write or flush is kept in the new field
  `Outcome::events_error`; nothing is written after it. `run` now flushes the
  sink itself, so other callers of the crate see the error too.
- `cosim_cmd.rs`: E1027 once, exit 1, no CSV. After another error of the run:
  second line, and second entry in the run report. `run_with` split off `run`,
  so that tests can inject a writer.
- `dead_ps` exactly when not 0.

## eval.md checks

| # | Result |
|---|---|
| C1 | pass `linux::t146_c1_full_device` (one short event; more than one buffer), `linux::t146_c1_full_device_after_e1023`; every system: 4 unit tests in `cosim_cmd.rs` with an injected writer |
| C2 | pass `t146_c2_all_events_are_in_the_file` |
| C3 | pass `t146_c3_dead_ps_is_logged` |
| C4 | pass `t146_c4_dead_ps_0_is_not_logged` |
| C5 | pass: tests of 057 unchanged |

Before the fix `t146_c1_*` (exit 0, empty standard error), C3 and C4 failed;
C2 passed. The unit tests need the new code: with the last flush unchecked 2
of 4 fail, with all write errors dropped 3 of 4.

## Base `db00f25` against `193d82c`

Scratch script with a fake endpoint, not in the repository, 1000 random cases
(`edge`, `pwm`, `pulses`, `uart`, input pins, `checkpoint`, both step modes,
with and without `--events`, protocol errors). Exit code, CSV, standard error
and every message to the endpoint: 1000 byte-identical. Events file (851
cases): 520 byte-identical, 331 differ only in `dead_ps` (572 `pwm` lines), as R2.
Not repeated after the merge of `dev` (145 changes the levels on purpose).

## Decisions

- 2026-12-15: the run goes on after a write error. Why: the ticket wants an
  E1023 that comes later as the first line, and a buffered error is often seen
  only at the end. Cost: a long run with a full disk is not cut short.
- 2026-12-15: another error of the run decides about the CSV: E1022, E1023,
  E1028 and E1013 keep their partial CSV also with a write error.
- 2026-12-15: `--events /dev/full` without any event: exit 0, nothing was lost.

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` at `52fe433` (`dev` `9341b3d` merged) | 1419 passed, 0 failed, 13 ignored |
| of it `lohuwika-cli --test cosim` | `test result: ok. 37 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out` |
| `cargo fmt --all --check` | pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker), Linux and `--target x86_64-pc-windows-gnu` | pass |
| `lohuwika-libcheck check --deny-warnings library/` | `checked 35 files: 0 errors, 0 warnings` |

## Test changes

None. 10 new tests.

## Not verified, open points

- Tests on Windows and macOS (CI). `cargo deny check`: not installed here,
  `Cargo.lock` unchanged. The 13 ignored tests (real lohuwika-emu among them).
- An error that the system reports only when the file is closed (some network
  drives) stays unseen.

# 144 - Summary

- Result: done. R1 to R3 met, eval C1 to C5 pass.
- Merged into: `dev` (by the main session)
- Version impact: Z
- Last complete progress: none, work done in one session, commit `318e41e`.

## Cause

Verified: the engine loop ends at `t >= target - 1e-14`. Three places in
`crates/lohuwika-cosim/src/run.rs` took "no step made" for "not there yet":

1. `Loop::run` waited for `time >= stop` (the ticket). Also with a stop time
   up to 0.01 ps after a whole ps (`.tran 1n 1000.005p`).
2. New: the inner loop for an open UART frame never ended, at the stop time
   (`.tran 1u 200u`, frame open) and in mid-run when the frame ends less than
   1e-14 s after an engine step.
3. New: `.tran` step of 10 fs or less: no step at all, hang from the start
   (`.tran 10f 5p`).

E0354: `t_e` = `ceil(stop)` in ps is after a stop time between two ps.

## Fix

- `run_past`: engine made no step and target before stop: aim further. No step
  with target = stop: engine is at its end.
- `run`: ends when all endpoints are at the stop time and the engine made no step.
- `land`: landing time at most `stop`.

## eval.md checks

Tests in `crates/lohuwika-cli/tests/cosim.rs`, each run killed after 20 s.

| # | Result |
|---|---|
| C1 | pass `t144_c1_*` (3 tests): listed values and 3 more, adaptive and `--fixed-step`; two endpoints; open UART frame |
| C2 | pass `t144_c2_event_at_the_last_ps` |
| C3 | pass `t144_c3_no_reply_in_the_last_window` |
| C4 | pass `t144_c4_event_after_the_last_ps`: E1028, P0007 |
| C5 | pass: binary comparison below; `t144_c5_windows_unchanged` pins the number of windows |

Before the fix the 3 `t144_c1_*` tests and `t144_c2_*` failed (hang, E0354);
C3, C4, C5 passed before and after.

## Base `b75dfe9` against branch

Scratch script with a fake endpoint, not in the repository. Compared: exit
code, CSV, standard error, events file, every message to the endpoint.

| Cases | Base | Branch |
|---|---|---|
| eval C5 and `10u 700u`, `1u 330u`; one and two endpoints, events, both step modes: 24 | exit 0 | 24 byte-identical |
| random (step 0.4 ps to 10 us, whole and fractional ps, 1 to 400 steps, one or two endpoints, `checkpoint`, UART, events up to the last ps): 3300 | 2467 exit 0 | 2467 byte-identical |
| | 10 E1027 (baud rate too high) | 10 byte-identical |
| | 336 no end within 6 s | 336 end, exit 0, last `advance` = stop |
| | 487 E0354 | 487 end, exit 0, last `advance` = stop |

3000 of the random cases ran with `318e41e`, 300 with the merged state
`8d22599`; the 24 ran with both.

## Decisions

- 2026-12-15: no copy of the `1e-14` in the co-simulation: "engine made no
  step" decides. Why: cannot drift from the engine, and changes only runs that
  hung before.
- 2026-12-15: 2 and 3 fixed here: same cause, same function, R1 says "every
  valid `.tran`".
- 2026-12-15: CSV ends at the last engine step, as without `--cosim`: for
  `.tran 11f 10p` the last time is `9.999e-12`. The engine tolerance is out of scope.

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` at `8d22599` (`dev` `c62f165` merged) | 1396 passed, 0 failed, 13 ignored |
| of it `lohuwika-cli --test cosim` | `test result: ok. 27 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out` |
| `cargo fmt --all --check` | pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker) | pass |
| `lohuwika-libcheck check --deny-warnings library/` | `checked 35 files: 0 errors, 0 warnings` |

## Test changes

None. 7 new tests.

## Not verified, open points

- Windows, macOS (CI). `cargo deny check`: not installed here, `Cargo.lock`
  unchanged. The 13 ignored tests (real lohuwika-emu among them).
- Stop times above 9223372 s: E1028 `must be at most 9223372036854775807`
  (ps limit of the protocol), as before. No hang.

# 180 - Summary

- Result: done. A DC voltage across an inductor without resistance is no operating point.
  `.tran` starts from 0 V and 0 A with the known warning, `.op` fails with a clear text.
- Merged into: `dev`
- Version impact: Z
- Last complete progress: commit `e031cff`, `tickets/180-operating-point-ideal-inductor-dc/PROGRESS.md`

## How it works

- In a real operating point every inductor has 0 V. More than 1 uV left: second solve with
  a step of 1e12 s. More than half of the voltage still there, or the solve fails: no
  operating point.
- `doubtful` and `refuted` in `transient.rs` hold the rules of 179 and 180. Both solvers do
  the second solve themselves; its counters and factors are dropped, so later steps keep
  their bits.

## eval.md checks

| # | Result |
|---|---|
| C1 | pass: `current_of_an_ideal_inductor_starts_from_zero` (compiled and general solver); on `45c4e32` 1.46e9 A |
| C2 | pass: `op_of_an_ideal_inductor_at_a_source_is_an_error` |
| C3, C4 | pass: `real_operating_points_stay` |
| C5 | pass: golden tests; suite50 50 of 50 byte-identical to `be2777b` |

Coupled windings: `coupled_inductors_at_a_source_start_from_zero` (Rust API; the netlist
import has no `K`).

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-17 | Test the voltage, not the size of the current | 1 uOhm gives a real 1e6 A |

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (Linux container, Chromium) | 1605 passed, 0 failed, 14 ignored |
| fmt, clippy `-D warnings` | pass |

## Test changes

None. New tests only.

## Not verified, open points

- Windows: only by CI.
- A loop with less than about 1 nOhm per mH counts as slow, not as wrong: its operating
  point is taken before the current has settled, as before.

# 199 - `--jobs` limited by the RAM budget, files and timing per run - Eval

## Setup

Release build, `CARGO_TARGET_DIR` of its own, idle machine for timings.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R4 | positive | as R4 | peak RSS <= budget + 10 %, output equal to `--jobs 1` |
| C2 | R2 | positive | `--mc 5 -o out/` | 5 files, each equal to its rows in the single CSV |
| C3 | R3 | positive | `--timing` with `.step` | one record per step |
| C4 | - | negative | `-o out/` where `out` is a file | exit 1, error text exact |

## Required tests

- `all`; suite50 `same` against the base (output of default runs unchanged)

## Done when

- All checks pass on Linux and Windows CI.

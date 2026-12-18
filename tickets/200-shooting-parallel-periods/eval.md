# 200 - Shooting: perturbed periods in parallel - Eval

## Setup

Release build, `CARGO_TARGET_DIR` of its own, idle machine for timings.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | 030 golden tests with `--jobs 1` and default | equal bits |
| C2 | R2 | positive | circuit with N >= 8 | speed-up table in SUMMARY |

## Required tests

- `all`; suite50 `same` against the base (output of default runs unchanged)

## Done when

- All checks pass on Linux and Windows CI.

# 193 - CSV writer: `auto` never slower than `--threads 1` - Eval

## Setup

Release build, idle machine, `CARGO_TARGET_DIR` of its own.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | every suite50 netlist and the RC chain of 2000 sections, `run -o out.csv`, `auto` and `--threads 1` alternately, 7 runs | `t(auto) <= t(1) / 0.98` for each |
| C2 | R1 | negative | the same on `dev` before the change | RC chain slower with `auto` (shows the gap) |
| C3 | R2 | positive | as C1 with the solver threads of 008 active | as C1 |
| C4 | R3 | positive | suite50 `same --threads 1` and default | 50 of 50 |

## Required tests

- all fast tests; measurement table in `SUMMARY.md`

## Done when

- All checks and required tests pass.

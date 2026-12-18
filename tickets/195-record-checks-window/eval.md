# 195 - Recording only the signals of the checks, and a time window - Eval

## Setup

Release build, `CARGO_TARGET_DIR` of its own, idle machine for timings.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | divider with `.meas vmid`, `--record checks` | header `time,v(mid)`, values equal to the full run |
| C2 | R1 | negative | `--record checks` without `.meas` | exit 2, E1071 |
| C3 | R2 | positive | `--window 1m,2m` | first row time >= 1m, last <= 2m, measurements equal to full run |
| C4 | R2 | negative | `--window 2m,1m` | exit 2, E1072 |
| C5 | R3 | positive | longest suite50 netlist | bytes and RSS lower than `--record all` (table in SUMMARY) |

## Required tests

- `all`; suite50 `same` against the base (output of default runs unchanged)

## Done when

- All checks pass on Linux and Windows CI.

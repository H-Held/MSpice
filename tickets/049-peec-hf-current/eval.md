# 049 - PEEC - Eval

## Setup

`cargo build --release --locked -p lohuwika-cli`. Fixtures: `bar.kicad_pcb`
(straight bar 20 mm × 1 mm × 35 µm), `two_bars.kicad_pcb` (two parallel bars,
2 mm apart), `return_paths.kicad_pcb` (signal trace over a plane, two return
paths: under the trace and beside it). Hand values of the formulas in the test.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R4 | positive | `hf bar --freq 1e6` | self inductance within 2 % of the Ruehli formula |
| C2 | R4 | positive | `two_bars` | mutual inductance within 2 % |
| C3 | R4 | negative | temporary copy: mutual inductances set to 0 | C2 and C5 tests fail |
| C4 | R4 | positive | `return_paths --freq 1e3` | split as DC of 036 within 1 % |
| C5 | R4 | positive | `return_paths --freq 1e7` | at least 90 % of return current under the trace |
| C6 | R4 | positive | `return_paths --freq 1e-3` | equals DC of 036 within 1 % |
| C7 | R5 | negative | `peec_grid_mm` 0.01 on a 100 mm board | exit 1, `error E0950: PEEC matrix needs <n> GB (limit 4 GB); raise peec_grid_mm to at least <x> mm`, before any large allocation |
| C8 | R5 | negative | fixture with nearly identical overlapping segments | warning `PEEC matrix ill-conditioned (cond <c>); ...` |
| C9 | R6 | positive | C5 twice | identical output |
| C10 | edge | negative | `--freq -5` | exit 1, `error E0951: frequency must be >= 0 Hz` |

## Required tests

- all tests of `lohuwika-layout`; large cases in `speed_medium`.

## Done when

- All checks pass on Windows and Linux.

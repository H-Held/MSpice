# 117 - `--fixed-step`: a PULSE/PWL ramp into a B source with a threshold aborts - Eval

## Setup

`cargo build --release --locked`. Netlists in `tickets/117-fixed-step-ramp-threshold/repro/`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `lohuwika run --fixed-step repro/r1_ramp_threshold.cir -o g.csv` | exit 0, `gmax` 1 V; first row with `v(g)=1` within 10 ns after 1.00909 us |
| C2 | R1 | positive | same netlist, adaptive and fixed step | edge time of `g` differs by at most 10 ns |
| C3 | R2 | negative | existing golden tests with ramps on smooth nodes | values unchanged (tolerance of the golden test) |
| C4 | R3 | negative | ramp into a node that oscillates inside every step (unit test) | still `source-ramp interpolation tolerance not reached` |
| C5 | R1 | positive | `repro/r1b_time_source.cir` with `--fixed-step` | unchanged result `gmax = 1` |

## Required tests

- all

## Done when

- All checks and required tests pass.

# 118 - Transient: fixed limit of 3 million steps stops long switching runs - Eval

## Setup

`cargo build --release --locked`. Netlists in `tickets/118-transient-step-limit/repro/`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `lohuwika run repro/r2_step_limit.cir` | exit 0, `vb_avg` 12 V +- 0.1 V |
| C2 | R2 | negative | `lohuwika run --max-steps 1000 repro/r2_step_limit.cir` | exit 1, stderr names `1000`, the time reached and `--max-steps` |
| C3 | R3 | negative | `--max-steps 0`, `--max-steps x` | exit 2, usage error text, no simulation |
| C4 | R1 | positive | `--fixed-step --max-steps 100000000` on the same netlist | exit 0 |
| C5 | R1 | positive | `lohuwika --help` | lists `--max-steps <n>` |

## Required tests

- all

## Done when

- All checks and required tests pass.

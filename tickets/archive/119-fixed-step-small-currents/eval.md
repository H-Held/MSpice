# 119 - `--fixed-step`: small currents next to fast switching are wrong by a factor of 10 - Eval

## Setup

`cargo build --release --locked`. Netlists in `tickets/119-fixed-step-small-currents/repro/`.
ngspice 45 for the reference values (optional, values in `repro/expected.md`).

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R2 | positive | `lohuwika run --fixed-step repro/endstufe/e02_offen_24v.cir` | `ipropi_adc_avg` 0.59 to 1.09 mV, `iout_rms` 1.05 to 1.95 mA |
| C2 | R3 | negative | same run, large values of `repro/expected.md` | each within 0.3 % |
| C3 | R1 | positive | `PROGRESS.md` | names the cause with a reduced netlist that shows it |
| C4 | R3 | negative | golden tests | unchanged |

## Required tests

- all

## Done when

- All checks and required tests pass.

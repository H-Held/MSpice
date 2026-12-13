# 137 - `--fixed-step`: settle after switch events too - Eval

## Setup

`cargo test --workspace --release` (golden tests included).

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R2 | positive | `small_current_switch.cir` with `--fixed-step` | `iout_rms` within 2 % of 4.922 mA |
| C2 | R1 | negative | same netlist, test asserts the old value is gone | 7.31 mA (+-2 %) fails the test |
| C3 | R3 | positive | golden test | 4 named cases pass with new counts; values within existing tolerances |
| C4 | R4 | negative | golden test, all other cases | sample counts and values unchanged |
| C5 | R4 | positive | `fixed_step_ramp`, `fixed_step_small_currents` | pass unchanged (except new switch-fixed assertion) |
| C6 | R5 | positive | read `docs/api/transient.md` | switch settling described, link to the closed decision |

## Required tests

- `all`.

## Done when

- All checks and required tests pass.

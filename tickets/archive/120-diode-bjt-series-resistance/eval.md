# 120 - SPICE import: diode `rs`, BJT `rb`, `re`, `rc` - Eval

## Setup

`cargo build --release --locked`; ngspice 45 for new golden data.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | diode `rs=0.05`, sweep by transient ramp 1 mA to 3 A | voltage within 0.5 % of ngspice |
| C2 | R1 | positive | diode `rs=0` | identical result to the same model without `rs` |
| C3 | R2 | positive | BJT `rb=10 re=0.5 rc=1`, output curve | within 0.5 % of ngspice |
| C4 | R4 | negative | `rs=-1` | import error with element name and `rs`, exit 1 |
| C5 | R1 | negative | unknown parameter `xyz=1` | still the existing error |

## Required tests

- all

## Done when

- All checks and required tests pass.

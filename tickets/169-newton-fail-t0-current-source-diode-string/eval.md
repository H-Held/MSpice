# 169 - Transient: Newton fails at t=0 with a current source on a diode string - Eval

## Setup

`cargo build --release -p lohuwika-cli`, run from `tickets/169-newton-fail-t0-current-source-diode-string/repro/`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `lohuwika run leak_diode_string.cir -o out.csv` | exit 0, CSV reaches 100 us |
| C2 | R1 | negative | same file with the line `I1 d 0 10u` changed to `I1 d nowhere_else` | parse error, exit code not 0 |

## Required tests

- All fast tests, plus one regression test per netlist in `repro/`.

## Done when

- All checks and required tests pass.

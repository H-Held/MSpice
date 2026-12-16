# 170 - Transient: Newton fails on a hard short on an inductive line - Eval

## Setup

`cargo build --release -p lohuwika-cli`, run from `tickets/170-newton-fail-hard-short-inductive-line/repro/`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `lohuwika run short_no_trip.cir -o out.csv` | exit 0; max shunt current within 5 % of an ngspice run with TMAX 0.5 ns |
| C2 | R2 | positive | `lohuwika run long_line_1pct.cir -o out.csv` | exit 0 |
| C3 | R1 | negative | `lohuwika run short_no_trip.cir --max-steps 10 -o out.csv` | step limit error, exit code 1 |

## Required tests

- All fast tests, plus one regression test per netlist in `repro/`.

## Done when

- All checks and required tests pass.

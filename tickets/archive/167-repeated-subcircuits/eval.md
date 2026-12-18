# 167 - Equal subcircuits: plan once, calculate side by side - Eval

## Setup

`cargo build --release --locked`, suite50.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | read `SUMMARY.md` | table for 25 circuits and a clear go or stop |
| C2 | R1 | negative | study on `rc_l3` (one ladder without `X`) | no group reported |
| C3 | R2 | positive | SHA-256 for `LOHUWIKA_SIMD=base`, default, `LOHUWIKA_CODE=table`, 50 circuits | equal |
| C4 | R2 | negative | unit test: two lists that differ in one sign | not one group |
| C5 | R3 | positive | suite tool, 5 runs | limits of R3 |
| C6 | R4 | positive | `plan_s` of 200 equal op-amp stages | at most half of Base |

C3 to C6 only if the study says go.

## Required tests

- all

## Done when

- All checks and required tests pass, or the study ends the ticket.

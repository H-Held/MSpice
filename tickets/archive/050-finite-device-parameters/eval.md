# 050 - Reject non-finite NMOS, diode and LED parameters - Eval

## Setup

`cargo test --release --locked --workspace`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | negative | `nmos("d","g","s", k, vth, lambda)` with each of `k`, `vth`, `lambda` = NaN, +inf, -inf | `invalid NMOS parameters` |
| C2 | R1 | positive | `nmos` with `k = 1e-3, vth = 0.7, lambda = 0` and `vth = -1.0` | `Ok` |
| C3 | R2 | negative | `diode` with `is` or `vt` = +inf or NaN | `invalid diode parameters` |
| C4 | R3 | negative | LED curve with `k`, `s` or `p` = +inf | `invalid LED curve parameters` |
| C5 | R4 | positive | golden test, `bench_circuits` 5 cases | 73/73 error 0; checksums as base |

## Required tests

- all

## Done when

- All checks and required tests pass.

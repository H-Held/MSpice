# 051 - Probed behavioural current source without function keeps current columns aligned - Eval

## Setup

`cargo test --release --locked --workspace`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | circuit with probed `Bi`, probed `V` and probed `L`; run | every sample `amps.len() == currents.len()` |
| C2 | R1, R2 | negative | unit test inside the crate: probed `Bi` with `fn_ = None` (or the invariant test of the edge case) | aligned columns, 0 A; before the fix the test fails |
| C3 | R3 | positive | golden test, `bench_circuits` | 73/73 error 0; checksums as base |

## Required tests

- all

## Done when

- All checks and required tests pass.

# 205 - Compiled solver: shorter operating point step only after a Newton failure - Eval

## Setup

Release build, `CARGO_TARGET_DIR` of its own.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R2 | positive | circuit with a Newton failure in the operating point step | still retries with a shorter step (count of retries > 0) |
| C2 | R2 | negative | circuit whose step fails the source check | no retry, same result as the general solver |
| C3 | - | positive | suite50 `same` | 50 of 50 |

## Required tests

- `all`

## Done when

- All checks pass on Linux and Windows CI.

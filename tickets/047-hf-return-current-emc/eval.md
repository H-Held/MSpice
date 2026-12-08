# 047 - HF return current and near field - Eval

Draft. Checks follow when `rd.md` is complete.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R2 | positive | trace over plane, two return paths, 10 MHz | at least 90 % under the trace |
| C2 | R2 | negative | same at 1 kHz | split by resistance, not under the trace |

## Required tests

- all.

## Done when

- `rd.md` complete, status `ready`, all checks defined and passing.

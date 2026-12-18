# 197 - Keep only failed runs, ring buffer around the failure - Eval

## Setup

Release build, `CARGO_TARGET_DIR` of its own, idle machine for timings.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `--mc 100` with tight check | CSV has rows only of failed runs, their values equal to `--record all` |
| C2 | R2 | positive | `pre-post=10,10` | at most 21 rows per failed run around the failure time |
| C3 | R3 | positive | check on `avg` | repeat named, rows equal to full run |
| C4 | - | negative | `on-fail` without `.check` | exit 2, E1075 |

## Required tests

- `all`; suite50 `same` against the base (output of default runs unchanged)

## Done when

- All checks pass on Linux and Windows CI.

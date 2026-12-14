# 136 - C5 limit of the coupled-inductor ripple - Eval

## Setup

`cargo test -p lohuwika-core --test inductor_types`

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R2 | positive | run the test | ratio about 0.62 inside 0.5625..0.6875 and inside 0.625 +-2 % |
| C2 | R1 | negative | read the band in the test | bound 0.375..0.625 gone; a ratio of 0.5 would fail |
| C3 | R3 | positive | read `docs/parts/inductors.md` | band 0.625 +-10 % and link to `decisions/closed/…` |

## Required tests

- `inductor_types`.

## Done when

- All checks and required tests pass.

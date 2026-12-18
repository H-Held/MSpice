# 204 - Solver team: a failing core counts twice, the panic text is lost - Eval

## Setup

Release build, `CARGO_TARGET_DIR` of its own.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R2 | positive | unit test with 4 parts as above | no memory dropped while a core works; error returned |
| C2 | R2 | negative | the same test on dev before the fix | fails (shows the bug) |
| C3 | R3 | positive | worker panics with `boom` | `a core of the solver failed: boom` |
| C4 | - | positive | suite50 `same` default and `--threads 1` | 50 of 50 |

## Required tests

- `all`

## Done when

- All checks pass on Linux and Windows CI.

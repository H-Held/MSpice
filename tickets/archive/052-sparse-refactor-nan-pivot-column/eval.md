# 052 - Sparse LU refactor rejects a NaN below the pivot - Eval

## Setup

`cargo test --release --locked --workspace`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | negative | `SparseLu`: analyze a matrix, refactor with values whose update gives `inf - inf` below the pivot | `bad pivot`; before the fix `Ok` with NaN factors |
| C2 | R1 | positive | refactor with normal values after C1 | `Ok`, solution correct |
| C3 | R2 | positive | `LinearSolver` with `Auto`/`Klu`, matrix of C1 | same result or error text as `Dense` |
| C4 | R3 | positive | golden test, `bench_circuits` | 73/73 error 0; checksums as base |

## Required tests

- all

## Done when

- All checks and required tests pass.

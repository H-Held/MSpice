# 150 - Op-amp: limited state, fast recovery after overdrive - Eval

## Setup

```sh
cargo build --release --locked -p lohuwika-cli -p lohuwika-libcheck
```

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | Test part, signal with `tau` 1 ms, `max` 1, input 10 for 5 ms, then 0 | state never above 1; 1 ms after the step `exp(-1)` within 1 % |
| C2 | R1 | negative | `max` without `tau` | validator error with code, file, line; exit 1 |
| C3 | R1 | negative | constant `min` above `max` | validator error with code, file, line; exit 1 |
| C4 | R2 | positive | `library-test library` and all netlists of the repository, before and after | output byte-identical except `generic_opamp` |
| C5 | R3 | positive | `library-test library --part generic_opamp` | all PASS, tolerances unchanged |
| C6 | R4 | positive | new recovery test | PASS |
| C7 | R4 | negative | recovery test on a library copy without the limits | error E0206 |
| C8 | R5 | positive | `lohuwika-libcheck check --deny-warnings library/` | 0 errors, 0 warnings |

## Required tests

- One test per check, golden tests unchanged.

## Done when

- All checks and required tests pass.

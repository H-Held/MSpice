# 162 - Compiled solver: netlist to machine code, always on - Eval

## Setup

`cargo build --release --locked`, Base and ticket branch. `N=scripts/bench/suite50/netlists`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `lohuwika run --timing $N/<all>.cir` | `solver` is `machine code`, `fallback` is `null`, 50 of 50 |
| C2 | R1 | negative | C1 on a machine or container without any compiler installed | the same result |
| C3 | R2 | positive | all tests, `git diff` of `engine-golden/` and existing tests | pass, no change |
| C4 | R3 | positive | SHA-256 of the CSV with `LOHUWIKA_CODE=table`, `LOHUWIKA_SIMD=base`, `--threads 1, 4, auto` | equal, 50 of 50 |
| C5 | R3 | negative | unit test: swap two operands of one subtraction in the table | test of equal bits fails |
| C6 | R4 | positive | accuracy comparison of the suite tool with the old engine on the same time points | worst ratio at most 1.05 |
| C7 | R4 | negative | the same comparison with one signal scaled by 1.001 | comparison fails and names the signal |
| C8 | R5 | positive | suite tool, 5 runs | at least 8.0 on the long class, none below 0.95 |
| C9 | R6 | positive | netlist with a BJT with Early voltage (`vaf`) | `fallback` is `Early effect`, CSV byte-identical to Base |
| C10 | R6 | negative | netlist with a node without DC path that Base rejects | same text and exit code as Base |
| C11 | R7 | negative | test that makes the allocation of executable memory fail | run succeeds, `solver` is `table`, CSV equal |
| C12 | R8 | positive | read the review report | every `unsafe` block listed, no open finding |

## Required tests

- all, on Windows and Linux

## Done when

- All checks and required tests pass.

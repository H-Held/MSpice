# 163 - Compiled solver for the remaining parts and modes - Eval

## Setup

`cargo build --release --locked`. One test netlist per part in
`crates/lohuwika-cli/tests/data/compiled/`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `lohuwika run --timing` on each test netlist | `fallback` is `null` |
| C2 | R1 | negative | netlist with a part left out by R2 | `fallback` names it, CSV byte-identical to the general solver |
| C3 | R2 | positive | read `SUMMARY.md` | table of reasons with counts |
| C4 | R3 | positive | old engine on the time points of each run | all nodes within the limit |
| C5 | R3 | negative | the same with `vaf` changed by 1 % in one netlist | comparison fails |
| C6 | R4 | positive | `filt_l3` and `timer_l1` with interpreter and compiled formulas | equal SHA-256 |
| C7 | R4 | negative | formula with division by zero | same result or error text as the interpreter |
| C8 | R5 | positive | median of 5 runs, 50 equal parts | at least 2.0 times |

## Required tests

- all

## Done when

- All checks and required tests pass.

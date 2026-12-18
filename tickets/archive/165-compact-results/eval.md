# 165 - Results of long runs: less memory, less disk space - Eval

## Setup

`cargo build --release --locked`. Long netlist: `smps_l1` with 45 times the stop time (about 16 million
rows, 7.1 GB as raw values). Container: `docker run --memory=2g --memory-swap=2g`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | long netlist in the 2 GB container, `--format bin` | exit 0, peak memory below 2 GB, same SHA-256 of the CSV as without limit |
| C2 | R1 | negative | the same with a temporary folder of 100 MB | exit 1, `error: out of memory for results at t = `, no temporary file left |
| C3 | R2 | positive | sizes of packed blocks, 25 long circuits | geometric mean at most 50 % |
| C4 | R2 | negative | random bit patterns, NaN, infinity, `-0.0`, denormals through the packer | every bit equal, size at most 103 % |
| C5 | R3 | positive | `run --format bin` then `convert`, against direct CSV, 50 circuits; one old version 1 file | byte-identical |
| C6 | R3 | negative | file cut by one byte; one byte changed in a block length | exit 1, `table file is damaged or incomplete`, old output unchanged |
| C7 | R4 | positive | `--digits 9` | every value within 1e-9 relative, time column exact, file smaller than with 17 |
| C8 | R4 | negative | `--digits 3` | exit 2, `lohuwika: error: option --digits needs a number from 6 to 17` |
| C9 | R5 | positive | `.save v(out)` with `.meas` on `v(in)` | CSV has time and `v(out)`, measurement correct |
| C10 | R5 | negative | `.save v(nope)` | exit 1, file and line, `.save: unknown signal 'v(nope)'` |
| C11 | R6 | positive | `--thin 1e-4`, interpolated on all old points | error within the limit, fewer rows, notice with both counts |
| C12 | R6 | negative | RC circuit with one 10 ns pulse, `--thin 1e-2` | pulse still in the file; without `--thin` all rows are there |
| C13 | R7 | positive | long class to CSV, median of 5, Base and branch | at most 3 % slower |
| C14 | R8 | positive | Python reader of the documentation on one file | same values as the CSV |

## Required tests

- all

## Done when

- All checks and required tests pass.

# 166 - Reuse stored results when nothing changed - Eval

## Setup

`cargo build --release --locked`. Empty cache folder per test. `N=scripts/bench/suite50/netlists`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R3 | positive | `lohuwika run --cache` twice, `cache_min_seconds = 0`, 10 netlists | second run prints `cache: hit`, CSV, stderr warnings and exit code equal |
| C2 | R1 | negative | `run` without option; `--cache --no-cache` | no cache folder created |
| C3 | R4 | negative | change one by one: resistor value, node name, model value, included file, library part, `reltol`, stop time, fast level | every time `cache: miss, changed: ` with the changed line; CSV equals a run without cache |
| C4 | R4 | positive | change comment, spaces, title, `--threads`, `.meas` | hit; new measurement correct |
| C5 | R2 | positive | `--reuse old.bin` with unchanged netlist | CSV equals a new run |
| C6 | R2 | negative | `--reuse old.bin` after a changed value | exit 1, `error E1460: stored result does not fit: changed: `, no output file |
| C7 | R2 | negative | `--reuse` with a version 1 file | exit 1, `error E1461: result file has no circuit information` |
| C8 | R3 | negative | entry with one changed byte | `W1460 cache entry damaged, simulated again`, correct CSV |
| C9 | R4 | negative | force the same file name for two circuits (test hash that returns 0) | second circuit gets its own correct result |
| C10 | R6 | positive | circuit of 10 ms with the default limit | nothing stored |
| C11 | R7 | positive | limit 10 MB, five runs of 4 MB; `cache info`; `cache clear` | size at most 10 MB, oldest entry gone; folder empty |
| C12 | R7 | negative | read-only cache folder | run succeeds, `W1461 cache not writable: ` |
| C13 | R1 | negative | `--cache --cosim x.toml` | `cache: off for co-simulation`, nothing stored |
| C14 | R3 | positive | 8 processes with the same circuit at the same time | 8 equal CSV files, one valid entry |
| C15 | R9 | positive | `opamp_l2`, `filt_l3`, median of 5 | limit of R9 |
| C16 | R5 | positive | stderr of C1 and C3 | texts as in R5 |
| C17 | R8 | positive | after 062: `.step` with 5 values, then one value changed | 4 hits, 1 run. If 062 is not on `dev`: open point in `SUMMARY.md` |

## Required tests

- all

## Done when

- All checks and required tests pass.

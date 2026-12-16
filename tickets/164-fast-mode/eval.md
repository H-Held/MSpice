# 164 - Fast mode with selectable speed, safe for resonators - Eval

## Setup

`cargo build --release --locked`. `N=scripts/bench/suite50/netlists`. For time and error: copies of
the netlists without `tmax`. Reference: `reltol=1e-6` and a tenth of the original `tmax`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `lohuwika run --fast=1`, `=2`, `=3` and `--fast` on `rc_l1` | exit 0, `--fast` equals `--fast=2` byte by byte |
| C2 | R1 | negative | all 50 netlists without `--fast`, Base and branch | 50 of 50 byte-identical, no notice |
| C3 | R1 | negative | `--fast=4`, `--fast=0`, `--fast=x` | exit 2, `lohuwika: error: option --fast needs 1, 2 or 3`, no output file |
| C4 | R2 | positive | `.options fast=3` against `--fast=3` | equal CSV |
| C5 | R2 | negative | `.options fast=7` | exit 1, file and line, `.options fast: expected 1, 2 or 3` |
| C6 | R3 | positive | netlist with `.options reltol=1e-5`, `--fast=3` | notice shows `reltol 1e-5` |
| C7 | R4, R5 | positive | `.tran 1u 1m` with `--fast`; with `--max-step 2u` | largest step at most 20 us; at most 2 us |
| C8 | R5 | negative | `--max-step 0`, `--max-step abc` | exit 2, `lohuwika: error: option --max-step needs a positive time in seconds` |
| C9 | R6 | positive | `--fast` with `--report json r.json` | notice on stderr, report has mode and level |
| C10 | R7 | positive | read `--help` and `docs/api/fast-mode.md` | table, warning and "when not to use" present |
| C11 | R8 | positive | `filt_l2`, `osc_l1` at levels 1 and 2 | limits of R8 |
| C12 | R8 | negative | C11 with the protection switched off in a test build | frequency or signal limit missed on at least one circuit |
| C13 | R9 | positive | RC circuit with one 10 ns pulse in a 10 ms run, level 3 | pulse in the result, peak within 5 % of normal mode |
| C14 | R9 | negative | the same comparison with the pulse removed from one result | comparison reports a missing spike |
| C15 | R10 | positive | 25 long circuits, level 2 against normal, median of 5 | at least 2.0 times, none below 0.95 |
| C16 | R8 | positive | `smps_s2` at level 3 | output voltage within 2 % of normal mode, or cause and limit documented |
| C17 | R6 | negative | `--fast --fixed-step` | exit 2, `lohuwika: error: --fast cannot be used with --fixed-step` |

## Required tests

- all

## Done when

- All checks and required tests pass.

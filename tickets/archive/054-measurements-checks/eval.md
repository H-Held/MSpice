# 054 - Measurements with limits, PASS/FAIL for CI - Eval

## Setup

`cargo build --release --locked`. Test netlists in `crates/lohuwika-cli/tests/data/meas/` (new): RC step 1 kΩ, 1 µF, 5 V step at 1 ms, `.tran 10u 20m`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `lohuwika run rc_max.cir` (`.meas tran vmax max v(out)`) | table row `vmax`, value 5.000 V ±0.5 % |
| C2 | R1 | negative | same, signal `v(nope)` | exit 1, stderr `error E1000: .meas vmax: unknown signal 'v(nope)'` |
| C3 | R2 | positive | `find v(out) at=2m` | value 5·(1−e^−1) = 3.161 V ±0.5 % |
| C4 | R2 | negative | `at=50m` (after `.tran` end) | exit 1, `E1002`, reason `empty window` |
| C5 | R3 | positive | trig `v(out)` val=0.5 rise=1, targ val=4.5 rise=1 | value 2.197 ms ±1 % (ln 9 · τ) |
| C6 | R3 | negative | targ val=6 (never reached), with `.check` | value `undefined`, result `FAIL`, exit 3 |
| C7 | R4 | positive | 1 kHz square 25 % duty into R | value 25.0 % ±0.5 |
| C8 | R4 | negative | DC source, `duty` | value `undefined`, warning `not reached` line, exit 0 without `.check` |
| C9 | R5, R6, R7 | positive | `.check vmax min=4.9 max=5.1` | `PASS`, exit 0 |
| C10 | R5, R7 | negative | `.check vmax max=4` | `FAIL`, exit 3, last line `error E1001: 1 of 1 checks failed` |
| C11 | R5 | negative | `.check vmax` without min/max | exit 1, `E1002` |
| C12 | R5 | negative | `.check foo max=1` | exit 1, `error E1004: .check 'foo': no such .meas` |
| C13 | R1 | negative | two `.meas vmax` | exit 1, `E1003` names both lines |
| C14 | R8 | positive | run `rc.cir` with and without `.meas` lines, `-o` | both CSV files byte-identical |
| C15 | R9 | positive | `lohuwika --help` | text names `.meas`, `.check`, `exit code 3` |
| C16 | - | positive | `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| C17 | R6 | negative | `.meas` without `.check`, trig never reached | result column `-`, not `FAIL`, exit 0 |
| C18 | R8 | negative | failing `.check`, `-o out.csv` | `out.csv` byte-identical to the run without `.check` |
| C19 | R9 | positive | link check `docs/api/measurements.md` | all links valid |
| C20 | R9 | negative | temp copy of `docs/api/measurements.md` with one broken link, link check | check fails and names the link |

## Required tests

- `all`

## Done when

- All checks pass, `docs/api/measurements.md` exists, golden tests unchanged.

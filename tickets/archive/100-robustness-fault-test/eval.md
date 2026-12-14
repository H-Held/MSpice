# 100 - Robustness test: open, short and drift of every part - Eval

## Setup

`cargo build --release --locked`. Test netlist: 10 V divider R1 = R2 = 10 kΩ
with `.check v(out) 4.5..5.5 V`, plus RC low pass example from `examples/`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R2 | positive | `lohuwika robust divider.cir` | 4 faults (R1 open, R1 short, R2 open, R2 short), all 4 break the check |
| C2 | R2 | positive | `--faults drift --drift 5` | 4 drift variants, none breaks the check |
| C3 | R1 | negative | `--drift 0` | exit 2, `error E1313: --drift must be > 0 and < 100` |
| C4 | R1 | negative | `--parts R9` | exit 2, `error E1312: unknown part 'R9'` |
| C5 | R3 | negative | netlist without `.check` | exit 1, `error E1310: robust needs at least one .check in the netlist` |
| C6 | R3 | negative | check limit 1..2 V | exit 1, `error E1311: baseline run fails check '...'; fix it before the robustness test` |
| C7 | R4 | positive | `--json out.json` | JSON valid against `docs/api/robust.md`, summary line printed |
| C8 | R4 | negative | temp copy of the JSON schema with a required field removed from the output (test helper) | schema validation fails |
| C9 | R5 | positive | netlist where a short makes a node floating | that variant "breaks: no convergence" with engine code, run continues, exit 0 |
| C10 | R6 | positive | `--threads 1` and `--threads 8` | JSON byte-identical |
| C11 | R6 | negative | `--threads 0` | existing threads error code and text |
| C12 | R2 | negative | multi-pin part (3 pins) with `--faults short` | 3 short faults (one per pin pair), not 1 |
| C13 | R3 | positive | divider run | baseline run listed first in the output, then the variants |
| C14 | R5 | negative | variant that converges | not marked `no convergence` |

## Required tests

- `all`

## Done when

- All checks pass; docs and CHANGELOG (Y).

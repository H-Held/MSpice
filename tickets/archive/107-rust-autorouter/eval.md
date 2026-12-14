# 107 - Multicore autorouter in Rust (PathFinder): core - Eval

## Setup

`cargo build --release --locked`; `kicad-cli` (KiCad 10) on PATH for DRC.
Reference boards in the crate's test data.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R6 | positive | `lohuwika route small.kicad_pcb` | exit 0; `kicad-cli pcb drc` on the result: 0 errors, 0 unconnected |
| C2 | R6 | positive | dense 2-layer and 4-layer boards | same as C1 |
| C3 | R2 | positive | board with a net class of 0.5 mm width | all tracks of that class 0.5 mm |
| C4 | R2 | negative | board with keepout around one pad | exit 3, `route: 1 nets unrouted: <net>`, other nets routed |
| C5 | R3 | positive | 4-layer board, In1/In2 `blocked` | no track on In1.Cu or In2.Cu |
| C6 | R4 | positive | any run | original board hash unchanged; `-routed` file written |
| C7 | R5 | positive | stop after pass 2 (Ctrl+C in the test), then `--resume` | result equals an uninterrupted run |
| C8 | R5 | negative | `--resume` with the state of another board | exit 1, `error E1362: route state belongs to another board (hash mismatch)` |
| C9 | R7 | positive | `--threads 1` vs `--threads 8` | output files byte-identical |
| C10 | R8 | positive | dense board, peak memory (test measures) | < 1 GiB |
| C11 | R1 | negative | `--grid 0` | exit 2, `error E1361: --grid must be > 0 and ≤ 1 mm` |
| C12 | R2 | negative | missing file | exit 1, `error E1360: cannot read board '...': ...` |
| C13 | R3 | negative | layer `In1.Cu = "blocked"` with a net only reachable via In1 | net reported unrouted, nothing on In1.Cu |
| C14 | R4 | negative | `--out` equals the input path | exit 2, `error E1363: --out must differ from the input board`, input unchanged |
| C15 | R6 | negative | temp copy of the small board with an impossible clearance rule | DRC of the result reports errors, acceptance test fails |
| C16 | R7 | negative | test helper: shuffle commit order inside a pass | outputs differ, determinism test detects it |
| C17 | R8 | negative | test helper: memory limit 1 MiB | test fails with the measured peak |

## Required tests

- `all`

## Done when

- All checks pass; docs, THIRD_PARTY.md, CHANGELOG (Y).

# 103 - PCB eigenfrequencies (modal analysis) with component masses - Eval

## Setup

`cargo build --release --locked`. Test boards (generated in the tests):
rectangle 100 × 80 × 1.6 mm; same with 4 holes; same with a 20 g part.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R6 | positive | simply supported rectangle, 3 modes | each within 2 % of the Navier value |
| C2 | R6 | negative | test helper: compare with E 10 % too high | test detects > 2 % error and fails |
| C3 | R6 | positive | free-free rectangle | 6 modes ≤ 1 Hz, then elastic modes |
| C4 | R7 | positive | mesh h and h/2 | first frequency differs < 1 % |
| C5 | R3 | positive | 4 holes `fixed` vs `pinned` | fixed gives higher first frequency |
| C6 | R3 | negative | config names hole `H9` not on the board | exit 1, `error E1332: mounting hole 'H9' not found` |
| C7 | R4 | positive | add 20 g in the middle | first frequency lower than without mass |
| C8 | R4 | negative | part without mass and no config | line `no mass for: U3`, run exit 0 |
| C9 | R5 | positive | `--json m.json --png-dir p/` | JSON valid against `docs/api/mech.md`; one PNG per mode |
| C10 | R1 | negative | `--modes 0` | exit 2, `error E1331: --modes must be 1..100` |
| C11 | R2 | negative | board with open outline | exit 1, `error E1330: board outline is not closed at (...) mm` |
| C12 | R1 | positive | no supports | notice `notice: no supports; free-free modes (first 6 are rigid body)` |
| C13 | R2 | positive | config `[mech] e_gpa = 11` | first frequency lower by factor √2 ±2 % |
| C14 | R5 | negative | `--png-dir` into a read-only folder | exit 1, `error E1333: cannot write '<file>': ...`, JSON not written |
| C15 | R7 | negative | test helper: element size not halved but doubled | refinement test reports the expected order of change and fails if it is > 1 % |

## Required tests

- `all`

## Done when

- All checks pass; docs and CHANGELOG (Y).

# 032 - Layout analysis core - Eval

## Setup

`cargo build --release --locked -p lohuwika-cli`. Fixtures: `two_layer_small.kicad_pcb`
(4 footprints, 1 zone, 2 vias), made with KiCad 10, counts written down by
hand once in `tests/fixtures/README.md`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R2 | positive | `lohuwika layout info two_layer_small.kicad_pcb --json` | counts equal the hand counts in `README.md`; board size within 0.001 mm |
| C2 | R1 | negative | same with a KiCad 6 board fixture | exit 1, `error E0701: ... is not a KiCad 10 board (version <n>)` |
| C3 | R1 | positive | board with unknown extra token (fixture copy with `(lohuwika_test 1)` added) | exit 0, same counts as C1 |
| C4 | R3 | positive | config with 2 groups, `--group a` | only members of `a` in `results` |
| C5 | R3 | negative | config with key `colour = 1` | exit 1, `error E0702: unknown key 'colour' in <file>:<line>` with correct line |
| C6 | R4 | negative | config names pad `U9.1` (not on board) | exit 1, `error E0703: unknown pad 'U9.1'` |
| C7 | R5 | positive | run C1 twice | outputs byte-identical |
| C8 | R5 | negative | temporary copy: write floats without fixed format | C7 test fails (shows the test catches unstable output) |
| C9 | R6 | positive | `--save-baseline`, move one footprint by 1 mm in a fixture copy, `--compare` | `trend` per value present; moved value has `delta` not 0; warning `board changed since baseline (sha256 differs)` |
| C10 | R6 | negative | `--compare` without baseline file | exit 2, `error E0704: no baseline at '<path>'; run with --save-baseline first` |
| C12 | R8 | positive | `info --detail summary` on a board with 30 findings | 10 entries, `truncated: true`, hint `use --detail full` |
| C13 | R8 | negative | same with `--detail full` | all 30 entries, `truncated: false` |
| C11 | R7 | negative | missing board file | exit 1, `error E0700: cannot read board '<path>': ...` |

## Required tests

- all tests of `lohuwika-layout`.

## Done when

- All checks and required tests pass on Windows and Linux.
- `docs/api/layout.md` describes CLI, config format, JSON fields and codes E0700 to E0704.

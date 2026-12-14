# 046 - Current field viewer - Eval

## Setup

`cargo build --release --locked -p lohuwika-cli`. Fixtures of 036 (`strip`,
`fan_sym`, `fan_asym`) plus `plane_slot.kicad_pcb` (ground plane with a slot
between source and sink).

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `field strip --view s.html`, open in a headless browser (test script) | page loads with no network request; layer list present |
| C2 | R2 | positive | `strip`, 1 A | all arrows point from source to sink; |J| in the middle = 1 A / (5 mm · 0.035 mm) = 5.714 A/mm² within 1 % |
| C3 | R2 | negative | temporary copy: sign of J flipped in export | C2 test fails |
| C4 | R3 | positive | click (scripted) at strip middle | tooltip V, |J| as C2, direction 0° ± 1° |
| C5 | R4 | positive | click input pad of `fan_asym` | pad current 10 A out; streamlines end at all 4 branch pads; more lines to branch 1 |
| C6 | R4 | positive | board with ground pads only (no plane), click one ground pad | its current and the track path shown |
| C7 | R5 | positive | `plane_slot --json` | hotspot list names the slot ends as necks with |J| > 5 × median |
| C8 | R5 | negative | same board without slot | no neck entry at that place |
| C9 | R7 | positive | C1 twice | HTML and JSON byte-identical |
| C10 | edge | negative | `--ref-net NOPE` | exit 1, `error E0940: reference net 'NOPE' not found` |

## Required tests

- all tests of `lohuwika-layout`.

## Done when

- All checks pass on Windows and Linux. Screenshot of `fan_asym` view in `SUMMARY.md` folder.

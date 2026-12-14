# 109 - Inductor types in the library - Eval

## Setup

`cargo build --release --locked`; `lohuwika-libcheck library/`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | libcheck with one part per construction | all pass |
| C2 | R1 | negative | `construction = "spring"` | libcheck fails with the invalid-field code, names `construction` |
| C3 | R2 | positive | current ramp through gapped and ungapped generic parts | gapped L drops < 10 % up to rated current; ungapped drops > 50 % within 20 % above its limit |
| C4 | R2 | negative | table rising with current | `error E1370: ...: l_vs_current must not rise with current` |
| C5 | R3 | positive | two-phase buck, coupled k = −0.6 vs two single L | phase ripple lower with coupling; ratio 0.5 ±25 % |
| C6 | R3 | negative | k = 1.0 | `error E1371: ...: coupling k must satisfy |k| < 1` |
| C7 | R4 | positive | bead at 0 A, 1 A, rated, 100 MHz | 105 Ω, 15 Ω, 4 Ω each ±10 % |
| C8 | R4 | negative | current above the last table point | notice once, impedance of the last point |
| C9 | R6 | positive | spiral 4.7 µH geometry | modified Wheeler value ±5 % |
| C10 | R7 | positive | link check docs page | all links valid |
| C11 | R5 | positive | libcheck part with `gap_position = "center_leg"`, `gap_width_mm = 0.3` | passes; values readable through the libformat API test |
| C12 | R5 | negative | `gap_width_mm = -1` | libcheck fails with the invalid-field code, names `gap_width_mm` |
| C13 | R7 | negative | temp copy of the docs page with one broken link | link check fails and names it |
| C14 | R6 | negative | spiral with outer diameter ≤ inner | `error E1372: <part>: outer diameter must be larger than inner` |

## Required tests

- `all`

## Done when

- All checks pass; docs and CHANGELOG (Y).

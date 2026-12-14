# 036 - PCB copper: DC current distribution - Eval

## Setup

`cargo build --release --locked -p lohuwika-cli`. Fixtures (KiCad 10, own
drawing): `strip.kicad_pcb` (copper strip 50 mm × 5 mm, 35 µm, pads at both
ends), `fan_sym.kicad_pcb` (input pad in centre, 4 equal branches),
`fan_asym.kicad_pcb` (input pad near branch 1).

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R5 | positive | `dc strip`, 1 A in, other end 0 V, `grid_mm` 0.25 | voltage drop / 1 A within 1 % of `ρ·L/(W·t)` = 4.794 mΩ (ρ = 1.678·10⁻⁸ Ω·m) |
| C2 | R5 | negative | temporary copy: drop thickness from σ·t | C1 test fails |
| C3 | R5 | positive | any run | current conservation error < 10⁻⁹ relative |
| C4 | R6 | positive | `fan_sym`, 10 A | branch currents 2.5 A each within 0.1 % |
| C5 | R2, R6 | negative | `fan_asym`, 10 A | branch 1 current > 2.5 A and the largest; sum = 10 A |
| C6 | R4 | positive | strip with uniform 120 °C | R rises by factor 1.393 within 0.1 % |
| C7 | R7 | positive | C4 twice | identical JSON |
| C8 | E0900 | negative | sink removed | exit 1, `error E0900: no path from source 'in' to any sink` |
| C9 | E0901 | negative | `grid_mm` 0.0001 | exit 1, `error E0901: grid has <n> cells; raise grid_mm` |

## Required tests

- all tests of `lohuwika-layout`.

## Done when

- All checks pass on Windows and Linux. Runtime of C4 in `SUMMARY.md` (median of 5).

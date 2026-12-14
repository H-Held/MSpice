# 037 - PCB thermal - Eval

## Setup

`cargo build --release --locked -p lohuwika-cli`. Fixtures of 036 plus
`fin.kicad_pcb` (copper strip 100 mm × 10 mm, 70 µm, heat source 1 W at one end).

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R6 | positive | `thermal fin --steady` | temperature along strip matches analytic fin solution (in test) within 2 % |
| C2 | R6 | negative | temporary copy: drop convection on one side | C1 test fails |
| C3 | R6 | positive | `fan_asym`, 10 A, 60 s | energy balance error < 10⁻⁶ per step |
| C4 | R4 | positive | `fan_asym`, 10 A, 300 s | branch 1 current at 300 s lower than at 0 s (copper tempco evens currents); still the largest |
| C5 | R4 | negative | same with tempco 0 in config | branch currents at 0 s and 300 s equal within 10⁻⁶ |
| C6 | R5 | positive | `--png-every 60` | 6 PNG files, CSV with columns per pad |
| C7 | R7 | positive | C3 twice | identical CSV |
| C8 | E0911 | negative | strip, 500 A | exit 1, `error E0911: temperature <T> °C at (...) mm; model not valid` |
| C9 | E0912 | negative | `dt = 0` | exit 1, `error E0912: dt must be > 0` |

## Required tests

- all tests of `lohuwika-layout`. Long cases (> 2 s) in `speed_medium`.

## Done when

- All checks pass on Windows and Linux. Runtime of C4 in `SUMMARY.md`.

# 135 - ESP32 / ESP32-S3 power-on and fault scenarios - Eval

## Setup

`cargo build --release --locked -p lohuwika-cli`

## Checks

All in `crates/lohuwika-cli/tests/esp32_power.rs`. "detected" = exit 3, named
rows `FAIL`, last line `error E1001: <n> of <m> checks failed`.

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | negative | 5 V hot plug, LDO input, ceramic only | `vin_max` > 8 V, detected (`vin_max`), `vdd_max` PASS |
| C2 | R1 | positive | C1 + 100 uF, ESR 0.3 Ohm | exit 0, `vin_max` <= 6 V |
| C3 | R1 | negative | C1 + 100 uF, ESR 1 Ohm | detected (`vin_max`) |
| C4 | R1 | negative | 3.3 V hot plug on rail, ceramic only | detected, `vdd_max` within 1 % of RLC formula |
| C5 | R1 | positive | C4 + 220 uF, ESR 0.15 Ohm | exit 0, `vdd_max` <= 3.6 V |
| C6 | R2 | negative | UART TX high, VDD unpowered, no series R | detected (`i_inj`, `vdd_max`), diode formula within 1 %, rail in 2.43 to 2.8 V |
| C7 | R2 | positive | C6 with 10 kOhm | exit 0, `i_inj` within 1 % of formula |
| C8 | R3 | negative | 5 V direct on ADC pad | detected (3 rows), `i_clamp` > 50 mA |
| C9 | R3 | negative | 10 kOhm series only | detected (`pin_over`, `pin_max`), `i_clamp` PASS |
| C10 | R3 | positive | 10k / 15k divider | exit 0, `pin_max` within 0.1 % of 3.0 V |
| C11 | R4 | positive | 10 ms ramp, EN 10k / 1 uF | exit 0, `en_delay` within 1 % of formula, VDD 3.3 V at EN high |
| C12 | R4 | negative | EN cap missing | detected, `en_delay` within 1 %, VDD at EN high in brown-out window |
| C13 | R4 | negative | 1 s ramp, EN 10k / 1 uF | detected, `en_delay` within 1 %, VDD at EN high in brown-out window |
| C14 | R5 | negative | TX burst, 3.3 V over 1.5 Ohm | detected, `vdd_min` within 0.5 % of Thevenin, in brown-out window |
| C15 | R5 | positive | TX burst, 5 V over 1.5 Ohm, LDO dropout 0.3 V | exit 0, `vdd_min` > 3.25 V |
| C16 | R5 | negative | TX burst, 5 V over 2 Ohm, LDO dropout 1.1 V | detected, `vdd_min` within 0.5 % of formula |
| C17 | R7 | positive | read `docs/esp32-power-faults.md` | every scenario has circuit, limits, measured numbers, gaps |

## Required tests

- `cargo test --release --locked -p lohuwika-cli --test esp32_power`, plus all
  fast tests.

## Done when

- All checks and required tests pass.

# 135 - ESP32 / ESP32-S3 power-on and fault scenarios

- Status: in-progress
- Difficulty: medium (netlists, closed-form references, no engine change)
- Task: none
- Requested by: Lucas
- Locked by: Livadlol
- Base: dev
- Branch: ticket/135-esp32-power-faults
- Merge into: dev
- Needs: none
- Related: 054 (`.meas`, `.check`), 058 (ESP32 demo), 070 (part ratings, not done), 104 (interference)
- Decision: none
- Version impact: none (tests and docs only)

## Goal

Show that MSpice finds the usual power faults of a 3.3 V ESP32 board before
the board exists: hot plug ringing, back-powering, ADC overload, bad EN
timing, WiFi TX droop. Each fault as a safe and a bad circuit; the bad one
must be detected by measurement.

## Requirements

- R1: Hot plug of 5 V / 3.3 V over 1 uH cable into ceramic-only input:
  overshoot over the limit detected; with damping electrolytic below it.
- R2: UART TX before VDD: injected ESD current and phantom rail voltage
  detected; with 10 kOhm series R both in limit.
- R3: 5 V on ADC pin: clamp current, pin over VDD + 0.3 V and ADC range
  detected; series R alone fixes only the current; divider keeps all limits.
- R4: VDD ramp vs EN RC: EN must reach VIH at least 50 us after VDD 3.0 V.
  Missing EN cap and too slow ramp detected.
- R5: 500 mA WiFi TX burst over thin wires: rail droop below 3.0 V detected;
  local LDO keeps it.
- R6: Every scenario simulated by `mspice run`, limits as `.check`, bad
  variants exit 3 with `error E1001: <n> of <m> checks failed`.
- R7: `docs/esp32-power-faults.md`: circuits, assumptions, limits, measured
  numbers, what is detected and what not.

## Edge cases and errors

- Measurement out of limit: row `FAIL`, exit 3, last line
  `error E1001: <n> of <m> checks failed`.
- Value with closed form: measured value within 1 % (0.5 % for DC droop) of
  the formula.

## Affected areas

- `crates/mspice-cli/tests/esp32_power.rs` (new).
- `docs/esp32-power-faults.md` (new).

## Out of scope

- Engine changes. Part ratings (070). Destruction, latch-up, chip reset model.
- Vendor SPICE models, datasheet text.

## Decisions and assumptions

- 2026-12-13: Limits from public Espressif datasheets, own wording, rounded
  (assumed): VDD abs max 3.6 V, recommended 3.0 to 3.6 V, pin abs max VDD +
  0.3 V, brown-out 2.43 to 2.8 V, ADC full scale about 3.1 V (11 / 12 dB), EN
  VIH 0.75 x VDD, EN high at least 50 us after VDD good.
- 2026-12-13: Safe ESD diode current 2 mA (assumed, "few mA").
- 2026-12-13: Generic LDO input abs max 6.0 V (assumed).
- 2026-12-13: Chip = 41.25 Ohm (80 mA) + 10 uF + 100 nF; TX = +420 mA for
  2 ms; unpowered board = 1 kOhm (assumed).
- 2026-12-13: No part ratings in the engine (070 open): limits as `.check`.

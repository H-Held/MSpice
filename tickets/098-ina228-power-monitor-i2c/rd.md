# 098 - 20-bit power monitor with I²C (compatible INA228), full simulation

- Status: blocked
- Difficulty: expert (mixed-signal part: delta-sigma ADC timing, register map, I²C slave decoded from analog pin voltages, accumulation of energy and charge)
- Task: none
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/098-ina228-power-monitor-i2c
- Merge into: dev
- Needs: 010 (library parts instantiated in the engine on `dev`), 011 (state machines in the engine on `dev`)
- Related: 099 (SPI variant, shares the measurement core), 085/086 (Kelvin sense of the shunt), 041 (I2C timing tolerance), 057 (firmware drives the bus)
- Decision: none
- Version impact: Y

## Goal

A circuit with a current shunt and an INA228-type monitor shall simulate
completely: the analog front end sees the real shunt and bus voltage, the
part converts like the real chip, and any I²C master (firmware through
lohuwika-emu or a stimulus) reads correct register values over SDA/SCL.

## Requirements

- R1: Library part `generic_power_monitor_20bit_i2c`, `compatible = ["INA228"]`.
  Pins: IN+, IN−, VBUS, VS, GND, SDA, SCL, ALERT, A0, A1. Part data
  (TOML, libformat) with reference tests as for every part (LoHuWiKa#010).
- R2: Measurement core as its own module, reusable by 099: shunt voltage
  (differential IN+ − IN−), bus voltage (VBUS to GND), die temperature
  (from the engine's temperature, fixed value if no thermal model), with
  ADCRANGE ±163.84 mV (312.5 nV/LSB) and ±40.96 mV (78.125 nV/LSB), bus
  195.3125 µV/LSB, conversion times and averaging from ADC_CONFIG, results
  updated only at the end of each conversion (no instant values).
- R3: Derived registers CURRENT, POWER, ENERGY, CHARGE from SHUNT_CAL and
  CURRENT_LSB per the datasheet formulas (SHUNT_CAL = 13107.2·10⁶ ·
  CURRENT_LSB · R_SHUNT, ×4 with ADCRANGE = 1). ENERGY and CHARGE
  accumulate per conversion, reset by the reset bit.
- R4: Full register map with addresses, widths, reset values, read-only bits
  and manufacturer and device ID registers, taken from the datasheet as
  facts. No copied datasheet text or figures (AGENTS.md).
- R5: I²C slave decoded from pin voltages (thresholds VIL/VIH of the part
  data, open drain with external pull-ups): address from A0/A1 strapping
  (16 addresses), register pointer write, 2- to 5-byte reads MSB first, ACK
  and NACK, repeated start, standard, fast and fast-plus timing;
  high-speed mode `(assumed)` out of scope.
- R6: ALERT pin: limit registers (shunt over/under, bus over/under, temp,
  power), alert latch and polarity per DIAG_ALRT; conversion-ready alert.
- R7: Example `examples/ina228-shunt/`: 10 A through 0.5 mΩ shunt, 12 V bus,
  I²C master as a stimulus reading CURRENT every 10 ms; `.check` that the
  decoded current is 10 A ± 0.5 %.

## Edge cases and errors

- Shunt voltage beyond the range: register saturates at full scale, overflow
  flag set in DIAG_ALRT, no engine error.
- Address not matching A0/A1: part does not ACK; bus master sees NACK.
- Write to a read-only register: ignored, like the real chip.
- Invalid part data (unknown ADCRANGE): libcheck error with the existing code for invalid field values.
- Bus timing violated (setup/hold): notice `notice: <ref>: I2C timing violation at <t> s (<what>)`, transfer ignored.

## Affected areas

- `library/` part data and reference tests; engine part model module;
  `examples/ina228-shunt/`; `docs/` part page; `CHANGELOG.md`.

## Out of scope

- SPI variant (099). High-speed I²C mode. Thermal self-heating of the shunt.

## Decisions and assumptions

- 2026-12-11: Henry wants both INA228 (I²C) and INA229 (SPI); shared core here, SPI in 099.
- 2026-12-11: I²C is decoded from analog pin voltages, so any master works (firmware, stimulus) (assumed).
- 2026-12-11: Values from the TI datasheet are used as facts with section reference in the part data; no text copied.

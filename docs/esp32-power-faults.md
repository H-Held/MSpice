# ESP32 / ESP32-S3 power-on and fault scenarios

Ticket: LoHuWiKa#135. Test: `crates/lohuwika-cli/tests/esp32_power.rs` (C1 to C16).
Every scenario is a SPICE netlist run by `lohuwika run`. `.meas tran` measures,
`.check` holds the limit. Safe variant: exit 0, all `PASS`. Bad variant:
exit 3, `FAIL` rows, last line `error E1001: <n> of <m> checks failed`.
Measurements: [api/measurements.md](api/measurements.md).

**No destruction model.** LoHuWiKa does not break the chip. It compares
voltages and currents with the limits below. Above a limit = detected, not
simulated damage.

## Assumptions

Limits: assumptions from the public Espressif datasheets (ESP32, ESP32-S3),
rounded, own wording. Check the datasheet of the exact chip before use.

| Limit | Value | Used in |
|---|---|---|
| VDD absolute maximum | 3.6 V | 1, 4 |
| VDD recommended | 3.0 to 3.6 V | 4, 5 |
| Pin voltage absolute maximum | VDD + 0.3 V | 3 |
| Brown-out reset window | 2.43 to 2.8 V (level set in eFuse) | 2, 4, 5 |
| Safe current into one ESD diode | 2 mA (assumed, "few mA") | 2, 3 |
| ADC full scale at 11 / 12 dB attenuation | about 3.1 V | 3 |
| EN high level (VIH) | 0.75 x VDD = 2.475 V at 3.3 V | 4 |
| EN high after VDD good | at least 50 us | 4 |
| Generic LDO input absolute maximum | 6.0 V (assumed) | 1 |

Generic models (no vendor models):

- Chip: `Rl vdd 0 41.25` (80 mA at 3.3 V) + own 10 uF (5 mOhm ESR) + 100 nF.
- WiFi TX: current pulse +420 mA for 2 ms (500 mA total).
- Pin ESD: `generic_esd_diode` (`is=1e-14 n=1 cjo=1p`) pad to VDD and GND to
  pad. 0 V source `Vsh` in series with the upper diode: `i(vsh)` = injected
  current.
- LDO: `B` source `min(max(vin - dropout, 0), 3.3)`, input current = output
  current over a 10 mOhm sense resistor (`B` current source). Ideal: no
  loop, no line transient, no reverse current.
- Cable: 1 uH + 0.1 Ohm (USB / wall supply), thin wires 1.5 Ohm or 2 Ohm.

## 1. Hot plug, ceramic capacitors only

Circuit: source steps 0 -> V at 10 us, 1 uH + 0.1 Ohm cable, 10 uF ceramic
(5 mOhm). LC rings up to about 2x. `.tran 10n 200u`.

| Test | Variant | Measured | Limit | Result |
|---|---|---|---|---|
| C1 | 5 V into LDO input, ceramic only | `vin_max` 8.687 V; `vdd_max` 3.299 V | 6.0 V; 3.6 V | detected (vin) |
| C2 | + 100 uF electrolytic, ESR 0.3 Ohm | `vin_max` 4.985 V | 6.0 V | pass |
| C3 | + 100 uF electrolytic, ESR 1 Ohm | `vin_max` 6.832 V | 6.0 V | detected |
| C4 | 3.3 V straight on rail, ceramic only | `vdd_max` 5.205 V | 3.6 V | detected |
| C5 | + 220 uF electrolytic, ESR 0.15 Ohm | `vdd_max` 3.261 V | 3.6 V | pass |

- C4 matches closed form (series RLC, zeta 0.171): 5.202 V, within 1 %.
- Damping needs ESR near `sqrt(L/C)` = 0.32 Ohm. 1 Ohm ESR damps too little
  (C3).
- Ideal LDO model hides output overshoot (C1 `vdd_max` stays 3.3 V). Real LDO
  line transient: not simulated.
- TVS on 5 V not used: typical 5 V TVS clamps far above 6 V.

## 2. Data line before power (back-powering)

Circuit: USB-serial TX idles high, 3.3 V, 50 Ohm driver, into ESP32 RX. ESP32
VDD has no supply. Unpowered board = 1 kOhm (assumed: chip below brown-out,
flash, pull-ups) + chip caps. `.tran 10u 100m`.

| Test | Series R | `i_inj` | `vdd_max` | Limits | Result |
|---|---|---|---|---|---|
| C6 | none | 2.497 mA | 2.497 V | 2 mA; 1 V | detected (both) |
| C7 | 10 kOhm | 0.243 mA | 0.243 V | 2 mA; 1 V | pass |

- Both match the diode equation (3.3 V, 1050 Ohm or 11050 Ohm, one diode)
  within 1 %.
- C6: rail sits inside the brown-out window: chip half powered, undefined
  start. Test asserts 2.43 V < VDD < 2.8 V.
- Rail limit 1 V: assumed "no logic partly powered" level.

## 3. ADC overload (5 V on an ADC pin)

Circuit: ESP32 powered (3.3 V over 50 mOhm). 5 V step from a 10 Ohm source on
the ADC pad. `.tran 1u 1m`.

| Test | Front end | `i_clamp` | `pin_over` (pad - VDD) | `pin_max` | Result |
|---|---|---|---|---|---|
| C8 | direct | 93.1 mA | 0.772 V | 4.072 V | detected (all 3) |
| C9 | 10 kOhm series | 0.111 mA | 0.598 V | 3.894 V | detected (pin), current pass |
| C10 | 10 kOhm / 15 kOhm divider | 2.6 uA | -0.297 V | 2.999 V | pass |

Limits: `i_clamp` 2 mA, `pin_over` 0.3 V, `pin_max` 3.1 V (ADC range).

- C9: series R makes the current safe. Pin still 0.6 V over VDD: abs max
  broken, ADC reads full scale. Common practice accepts it with limited
  current; the datasheet limit does not.
- C10: divider 5 V -> 3.0 V, within 0.1 % of `5 * 15k / 25k`.
- Gap: supply is a source with 50 mOhm; it sinks current. Real LDO cannot
  sink: 93 mA injection above the 80 mA load would pump the rail up. Not
  simulated.

## 4. Slow supply ramp, EN RC

Circuit: VDD ramps 0 -> 3.3 V (PWL). EN = 10 kOhm to VDD, C to GND.
`en_delay` = time from VDD 3.0 V to EN 2.475 V. Limit: at least 50 us.

| Test | Ramp | EN cap | `en_delay` | VDD when EN high | Result |
|---|---|---|---|---|---|
| C11 | 10 ms | 1 uF | +10.185 ms | 3.300 V | pass |
| C12 | 10 ms | missing (1 pF) | -1.591 ms | 2.475 V | detected |
| C13 | 1 s | 1 uF | -149.09 ms | about 2.51 V | detected |

- All three match closed form within 1 % (RC on a ramp, then exponential).
- C12, C13: EN high while VDD is in the brown-out window (test asserts it):
  flash start sequence can fail.
- C13: RC 10 ms does not help a 1 s ramp. Use a supervisor or a slower RC.
- VDD when EN high: from the CSV in the Rust test. `.meas` has no
  "value at the time of another measurement".
- EN threshold fixed at 2.475 V; `.meas` cannot follow `0.75 x VDD` while
  VDD moves. Conservative while VDD < 3.3 V.

## 5. WiFi TX current peak, weak supply

Circuit: TX burst 500 mA for 2 ms. `.tran 1u 5m`. Limit: `vdd_min` at least
3.0 V.

| Test | Supply | `vdd_min` | Result |
|---|---|---|---|
| C14 | 3.3 V over thin wires (1.5 Ohm + 1 uH) straight to rail | 2.576 V | detected |
| C15 | 5 V over the same wires, local LDO, dropout 0.3 V | 3.295 V (LDO in 4.250 V) | pass |
| C16 | 5 V over 2 Ohm cable, LDO dropout 1.1 V | 2.914 V (LDO in 4.019 V) | detected |

- C14 matches Thevenin (3.184 V, 1.447 Ohm, 0.42 A) within 0.5 %. Rail in
  brown-out window: reset possible.
- C16 matches `(5 - 1.1 - 2.01 x 0.42) / (1 + 2.01 / 41.25)` within 0.5 %.
- Bulk cap does not fix C14: 0.84 mC per burst needs over 1 mF for 0.8 V.

## What LoHuWiKa detects, what not

Detects (by `.meas` + `.check`, exit 3, `E1001`):

- overshoot over a voltage limit, droop under a voltage limit
- current over a limit through a 0 V sense source
- order of two thresholds in time (`trig`/`targ`, negative delay)

Cannot (gaps, engine unchanged):

- No part ratings / abs-max check on elements (LoHuWiKa#070 not done): every
  limit is a `.check` line in the netlist.
- No destruction, latch-up or ESD-diode heating model.
- No brown-out or reset model of the chip; window checked by the test.
- `B` sources cannot use `i(...)` controls: LDO input current over a sense
  resistor.
- `.meas` cannot measure a diode or capacitor current directly (E1000): 0 V
  sense source needed.
- `.meas` has no value at the time of another measurement, no threshold that
  follows another signal: done in the Rust test from the CSV.
- No real LDO dynamics (loop, line transient, sink current, soft-start).

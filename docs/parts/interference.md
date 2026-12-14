# Interference sources

Test a circuit against real disturbances: the mains with odd loads on it,
EMC test pulses (burst, surge, ESD), conducted RF and a Wi-Fi router near a
trace. Ticket: LoHuWiKa#104.

Two ways to use them:

- **Ready-made parts**: SPICE subcircuits in
  [`library/spice/interference.lib`](../../library/spice/interference.lib),
  with source impedance and coupling network. One `.include` and one line:

  ```spice
  .include ../../library/spice/interference.lib
  Xsurge in 0 generic_surge_cdn_ll level=1k delay=1m
  ```

- **Source functions** of V and I elements (`mains`, `eft`, `surge`, `esd`,
  `rfam`, `wifi`, `telegraph`): the bare waveform, without network. Arguments
  are `key=value` pairs in parentheses; lists are numbers in parentheses:

  ```spice
  V1 l n mains(rms=230 f=50 harm=(3 5 0 5 3 0) dips=(0.1 0.1 50))
  ```

A complete example: [examples/emc-immunity](../../examples/emc-immunity/README.md)
(5 V regulator behind a TVS diode, surge 1 kV line-line).

The waveforms follow the published parameters of the IEC 61000-4-x basic
standards (rise time, duration, peak, source impedance, test levels). The
formulas and network values are our own fits to these parameters; no text or
figure of a standard is copied. For a real compliance test you still need
the standard and an accredited lab.

## Mains

| Part | Pins | Parameters (default) |
|---|---|---|
| `generic_mains_source` | `l n` | `rms` (230 V), `f` (50 Hz), `rs` (0.4 Ohm), `ls` (0.8 mH), `h3`, `h5`, `h7` (0 % of the fundamental), one dip: `dip_start` (0 s), `dip_dur` (1 ms), `dip_res` (100 %, no dip) |

US mains: `rms=120 f=60`. Source impedance 0.4 Ohm + 0.8 mH is an assumed
typical reference impedance of a low-voltage grid.

Source function `mains(rms= f= phase= harm=(...) dips=(...))`:

| Key | Default | Meaning |
|---|---|---|
| `rms` | 230 | RMS value of the fundamental in V |
| `f` | 50 | frequency in Hz |
| `phase` | 0 | phase of the fundamental in degrees (0: starts at 0 V rising) |
| `harm` | none | triples: order (integer >= 2), amplitude in % of the fundamental, phase in degrees |
| `dips` | none | triples: start in s, duration in s, remaining voltage in % (0 = interruption); dips must not overlap |

The voltage is `sqrt(2) rms (sin(w t + phase) + sum p/100 sin(n w t + phase_n))`,
times `residual / 100` during a dip. The dip switches at its start time,
whatever the phase.

## Odd mains loads

All loads take `v` (rated mains voltage, 230 V) and `f` where needed and
assume a mains voltage that starts at phase 0 at t = 0. Pins `l n`.

| Part | Parameters (default) | Model |
|---|---|---|
| `generic_dimmer_lamp` | `p` (60 W), `v`, `f` (50 Hz), `alpha` (90 degrees) | leading-edge phase-angle dimmer: the lamp (resistor of rated power) conducts from `alpha` after each zero crossing to the next one; `alpha = 0` is the full lamp |
| `generic_smps_load` | `p` (50 W), `c` (100 uF), `vmin` (50 V), `rdiode` (0.05 Ohm), `cx` (100 nF), `rx` (47 Ohm) | switch-mode supply: RC snubber, bridge rectifier, bulk capacitor and constant power behind it (resistive below `vmin`); draws short current peaks near the voltage peak |
| `generic_motor_inrush` | `p` (1 kW), `v`, `k` (6), `tau` (0.1 s), `ton` (0 s) | switched on at `ton`; current `k` times the rated current at the start, decaying with `tau` |
| `generic_compressor` | `p` (150 W), `v`, `k` (5), `tau` (0.15 s), `ton` (10 s), `toff` (20 s), `delay` (0 s) | runs `ton`, rests `toff`; inrush at every start |
| `generic_random_load` | `p` (500 W), `v`, `ton` (1 s), `toff` (2 s), `seed` (1) | resistive load switching at random; on and off times exponential with the means `ton`, `toff`; the same seed gives the same waveform |

Source function `telegraph(seed= ton= toff= low= high=)`: the random
switching signal of `generic_random_load` (starts at `low`, default 0 and 1).
It is generated up to the `.tran` stop time from a SplitMix64 generator.
At most 1000000 toggles (2 trace points each, about 32 MB) up to the stop
time; more is E1341 `<ref>: telegraph: more than 1000000 toggles up to the
.tran stop time (expected about <n>); use longer ton and toff or a shorter
.tran`, checked before the trace is built.

## Burst (EFT), IEC 61000-4-4

| Part | Pins | Parameters (default) |
|---|---|---|
| `generic_eft_generator` | `out ret` | `level` (1 kV open-circuit peak), `rep` (5 kHz), `delay` (0 s); 50 Ohm source impedance |
| `generic_eft_cdn` | `out ret` | the same, through the 33 nF coupling capacitor for power ports |

Source function `eft(level= rep= burst= period= delay=)`: open-circuit
voltage. Published parameters used: pulse rise time 5 ns (10 % to 90 %) and
duration 50 ns (width at 50 %) into 50 Ohm, each +-30 %; peak in 50 Ohm half
the open-circuit peak; 50 Ohm generator; repetition 5 kHz or 100 kHz; burst
15 ms at 5 kHz (75 pulses, so `burst` defaults to 75 / `rep`); burst period
300 ms (`period`). Levels 0.25, 0.5, 1, 2 and 4 kV (power and signal ports).
Pulse shape: double exponential with time constants 3.291 ns and 55.61 ns,
fitted to exactly 5 ns and 50 ns.

## Surge, IEC 61000-4-5

| Part | Pins | Parameters (default) |
|---|---|---|
| `generic_surge_generator` | `out ret` | `level` (1 kV open-circuit peak), `delay` (0 s) |
| `generic_surge_cdn_ll` | `out ret` | line-line coupling: generator + 18 uF (2 Ohm total) |
| `generic_surge_cdn_le` | `out ret` | line-earth coupling: generator + 10 Ohm + 9 uF (12 Ohm total) |

The combination wave generator gives 1.2/50 us open-circuit voltage and 8/20
us short-circuit current with the peak ratio 2 Ohm. Published parameters:
voltage front time 1.2 us +-30 %, duration 50 us +-20 %; current front time
8 us +-20 %, duration 20 us +-20 %. Front time `T1 = 1.67 (t90 - t30)` for the
voltage and `1.25 (t90 - t10)` for the current; duration from the virtual
origin to 50 % on the tail. Levels 0.5, 1, 2 and 4 kV.

Network (our fit to the four times and the 2 Ohm ratio): an energy capacitor
`Cc` 5.930 uF, charged by the step of the source function
`surge(level= scale= delay=)` (height `scale * level`, `scale` 1.0604, 10 ns
rise), `Rs1` 20.15 Ohm across it, `Lr` 10.87 uH and `Rm` 0.8141 Ohm in series
to the output, `Rs2` 26.15 Ohm across the output. Result: 1.200 us / 50.0 us
and 8.00 us / 20.0 us, peaks 1000 V and 500 A at 1 kV.

## ESD, IEC 61000-4-2

| Part | Pins | Parameters (default) |
|---|---|---|
| `generic_esd_generator` | `out ret` | `level` (4 kV), `delay` (0 s); current source with 330 Ohm in parallel |

Source function `esd(level= delay=)`: contact discharge current in A (use it
in an I element). Published parameters into a 2 Ohm target: first peak
3.75 A/kV (+-15 %), rise time 0.8 ns (+-25 %), 2 A/kV at 30 ns and 1 A/kV at
60 ns (+-30 %). Levels 2, 4, 6 and 8 kV (contact). Shape: sum of two Heidler
functions (n = 1.8; 1.1 ns/2 ns with 16.6 A and 12 ns/37 ns with 9.3 A at
4 kV), scaled with the level. With the 330 Ohm in parallel, 0.6 % of the
current stays in the generator at a 2 Ohm target.

## Conducted RF, IEC 61000-4-6

| Part | Pins | Parameters (default) |
|---|---|---|
| `generic_rf_cdn` | `out ret` | `level` (3 V EMF), `f` (10 MHz), `fm` (1 kHz), `depth` (0.8); 150 Ohm source impedance |

Source function `rfam(level= f= fm= depth= delay=)`:
`sqrt(2) level (1 + depth sin(2 pi fm t)) sin(2 pi f t)`. Published
parameters: 150 kHz to 80 MHz, 80 % AM at 1 kHz, 150 Ohm common-mode
impedance, level = RMS EMF of the unmodulated carrier; levels 1, 3 and 10 V.
Into 150 Ohm the carrier is half the EMF.

## Wi-Fi router near a trace

| Part | Pins | Parameters (default) |
|---|---|---|
| `generic_wifi_coupling` | `tin tout ref` | `v_ant` (10 V), `i_ant` (50 mA), `cm` (0.1 pF), `m` (1 nH), `f` (2.4 GHz), `burst` (1 ms), `duty` (30 %), `rise` (1 us), `delay` (0 s) |

Envelope model: the 2.4 GHz carrier is not simulated; the sources give its
amplitude. Inductive coupling: EMF `2 pi f m i_ant` in series with the trace
(from `tin` to `tout`). Capacitive coupling: current `2 pi f cm v_ant` into
`tout` against `ref`. Both during bursts of `burst` with `duty` (period
`burst / duty`); `duty = 0` couples nothing. Source function
`wifi(amp= burst= duty= rise= delay=)` gives the trapezoid envelope.

## Errors and notices

| Code | Text |
|---|---|
| E1340 | `<ref>: harmonics sum <p> % exceeds 100 %` (sum of the `harm` amplitudes) |
| E1341 | `<ref>: <function>: <reason>`: unknown or repeated key, missing `level`, malformed list, value out of range |

E1342 to E1349 are reserved for later interference errors. `<ref>` is the
element name as in other import errors (`v1`, `v.x1.v1` inside a subcircuit).

Notices (the run continues, exit code unchanged):

- `notice: <ref>: level <v> V outside IEC 61000-4-<x> levels`: the level is
  allowed but not one of the standard's test levels.
- `notice: <ref>: max step <dt> too large for rise time <tr>; reduced`: the
  `.tran` maximum step is above `tr / 5`. The engine then limits the step to
  `tr / 5` on the pulse fronts and to a coarser step on the tails (EFT, ESD,
  surge) or over the whole run (RF carrier, `tr` = quarter period); between
  pulses the normal step applies.

## Limits of the models

- No field solver: radiated immunity and near fields are given as coupling
  values (`cm`, `m`), not computed from geometry (LoHuWiKa#047, LoHuWiKa#049).
- The Wi-Fi source is an envelope; rectification of the carrier in
  nonlinear parts is not modelled.
- Generators are ideal linear networks: no arcing, no spark gap, no ESD air
  discharge, no generator saturation.
- Mains loads are resistive equivalents (no power factor of motors, no lamp
  filament warm-up, no triac holding current).
- Surge: one pulse per source; the polarity is the sign of `level`.
- The parts are SPICE subcircuits. TOML part files follow when the engine
  instantiates library parts (LoHuWiKa#010, LoHuWiKa#011).

See also: [measurements](../api/measurements.md),
[changelog](../../CHANGELOG.md).

# 119 - `--fixed-step`: small currents next to fast switching are wrong by a factor of 10

- Status: in-progress
- Difficulty: hard (cause unknown, needs measurement against ngspice first)
- Task: none
- Requested by: Lucas (ultrasonic board simulation of 2026-12-11)
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/119-fixed-step-small-currents
- Merge into: dev
- Needs: none
- Related: 117, 118 (same file `transient.rs`, merge early)
- Decision: none
- Version impact: Z

## Goal

In the DRV8874 output stage without load (`repro/endstufe/e02_offen_24v.cir`,
`.tran 20n 6m 0 10n`, `--fixed-step`) MSpice and ngspice 45 agree on all
large signals (<= 0.3 %), but the small current-sense value does not:

| Value | MSpice trapezoid | MSpice Gear | ngspice |
|---|---|---|---|
| `ipropi_adc_avg` | 10.2 mV | 0.002 mV | 0.84 mV |
| `iout_rms` | 3.0 mA | - | 1.5 mA |

The open-load threshold of a firmware is set from this value, so the error
changes a design decision. Large signals of the same run are correct.

## Requirements

- R1: Find the cause and record it in `PROGRESS.md` (suspects: trapezoid
  ringing on the 5 pF / 20 nH output after each 40 kHz edge, charge error at
  switch events, `restart` handling after `switch_events`).
- R2: With `--fixed-step` (default method) `ipropi_adc_avg` of
  `repro/endstufe/e02_offen_24v.cir` lies within 0.84 mV +- 30 %, and `iout_rms`
  within 1.5 mA +- 30 %.
- R3: Large signals of the same run stay within 0.3 % of the current values
  (table in `repro/expected.md`).

## Edge cases and errors

- Gear and trapezoid differ by orders of magnitude today: after the fix,
  both within the R2 band (assumed).

## Affected areas

- `crates/mspice-core/src/sim/circuit/transient.rs` and the integration
  method code; a reduced regression netlist under test data.

## Out of scope

- Adaptive mode accuracy (only check that it does not get worse).

## Decisions and assumptions

- 2026-12-11: values from `simulation_2026-12-11/ergebnisse/endstufe_mspice_vs_ngspice.md`
  (MSpice `dev` `8bc87d7`, ngspice 45, Linux container). Netlist and model
  copied to `repro/`.

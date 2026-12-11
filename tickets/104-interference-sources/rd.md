# 104 - Interference sources: mains, odd mains loads, burst, surge, ESD, RF from a router

- Status: in-progress
- Difficulty: expert (standard waveforms must meet their tolerances; coupling networks; stiff time constants from ns to ms)
- Task: none
- Requested by: Henry
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/104-interference-sources
- Merge into: dev
- Needs: none
- Related: 011 (noise sources and loads), 105 (conducted emissions), 047/049 (near field, radiated coupling), emu#024 (radio interference on the simulated medium)
- Decision: none
- Version impact: Y

## Goal

Henry wants to test circuits against real disturbances: the house mains
with strange loads on it, EMC test pulses, and RF from a nearby Wi-Fi
router. The sources are ready-made library parts, so a test is one line.

## Requirements

- R1: Mains source `generic_mains_source`: 230 V RMS 50 Hz default (config
  120 V/60 Hz), harmonics list (order, % of fundamental, phase), source
  impedance (default 0.4 Ω + 0.8 mH, assumed), dips and interruptions as
  `(start_s, duration_s, residual_%)` list.
- R2: Odd mains loads (library parts, current drawn from a mains source):
  phase-angle dimmer with lamp (firing angle), switch-mode supply with
  bridge rectifier and bulk cap (peak current), motor start inrush
  (multiple of rated current, decay time), compressor cycling, and a
  random-switching load (seeded).
- R3: EMC pulse generators with their coupling networks, waveform shapes per
  the standards: burst/EFT 5/50 ns (IEC 61000-4-4, 5 kHz and 100 kHz
  repetition, 0.5 to 4 kV), surge 1.2/50 µs open-circuit voltage and 8/20 µs
  short-circuit current (IEC 61000-4-5, 2 Ω and 12 Ω), ESD contact discharge
  current (IEC 61000-4-2 levels 1 to 4).
- R4: RF disturbance: conducted RF on a cable (IEC 61000-4-6 style, 150 kHz to
  80 MHz, 1 kHz 80 % AM, through a 150 Ω coupling network) and a Wi-Fi router
  burst source (2.4 GHz carrier as envelope model, burst length and duty
  configurable) for near-field coupling into a trace via a mutual
  capacitance/inductance given in config.
- R5: Each source has reference tests that check the waveform against the
  standard's tolerances (rise time, duration, peak) in a calibration load
  (50 Ω, short circuit, open circuit as the standard says).
- R6: Example `examples/emc-immunity/`: 5 V regulator input with TVS diode,
  surge 1 kV line-line; `.check` output stays within 5 V ± 10 % after 1 ms.
- R7: Docs `docs/parts/interference.md`: parameters, standard reference,
  limits of the model (no radiated field solver here).

## Edge cases and errors

- Level outside the standard's defined levels: allowed, notice `notice: <ref>: level <v> outside IEC 61000-4-<x> levels`.
- Harmonics sum above 100 %: libcheck/import error `error E1340: <ref>: harmonics sum <p> % exceeds 100 %`.
- Time step too large for ns pulses: notice `notice: <ref>: max step <dt> too large for rise time <tr>; reduced` and the engine limits the step.

## Affected areas

- `library/` new parts and reference tests; engine source models; `examples/emc-immunity/`; `docs/parts/interference.md`; `CHANGELOG.md`.

## Out of scope

- Conducted emission measurement (105). Field solver for radiated immunity (047/049).

## Decisions and assumptions

- 2026-12-11: Waveform values from the IEC 61000-4-x standards as facts with section reference; no copied text or figures.
- 2026-12-11: Mains impedance 0.4 Ω + 0.8 mH (assumed, typical reference impedance range).
- 2026-12-11: E1340 to E1349 reserved (assumed).

# 065 - AC small-signal analysis `.ac`

- Status: ready
- Difficulty: expert (linearisation of every device model, complex sparse solver, numerics)
- Task: none
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/065-ac
- Merge into: dev
- Needs: 061 (operating point API on `dev`)
- Related: 066, 067 (build on it), 008 (sparse LU), 054 (`.meas ac`)
- Decision: none
- Version impact: Y

## Goal

Frequency response: gain, phase, bandwidth, filter curves. Most asked
analysis after transient.

## Requirements

- R1: `.ac dec|oct|lin <points> <fstart> <fstop>`; sources with `ac <mag> [<phase>]`.
- R2: Linearisation at the operating point of 061 for every device model the
  engine has (R, L, C, sources, controlled sources, diode, BJT, MOSFET,
  behavioural sources by derivative). A model without small-signal form:
  error E1071.
- R3: Complex sparse LU solve per frequency (complex version of the own
  sparse LU, or a separate complex solver).
- R4: CSV: `freq_hz`, then per node `mag_db(<net>)`, `phase_deg(<net>)`;
  `--ac-format ri` gives real and imaginary parts.
- R5: With 054: `.meas ac <name> max|find|when ...` (e.g. −3 dB frequency).

## Edge cases and errors

- No `ac` source: `error E1070: .ac: no source with ac magnitude`, exit 1.
- Model without small-signal form: `error E1071: .ac: element <e> (model <m>) has no small-signal model`, exit 1.
- Singular matrix at a frequency: `error E1072: .ac: singular matrix at <f> Hz`, exit 1, CSV up to last good frequency.
- `--ac-format` other than `db`, `ri`: `error E1077: --ac-format must be db or ri`, exit 2.

## Affected areas

- `crates/lohuwika-core/` (small-signal stamps per model), `crates/lohuwika-math/` (complex solve), directive parsing, CLI, docs, `CHANGELOG.md`.

## Out of scope

- Noise (066), pole-zero (067), S-parameters.

## Decisions and assumptions

- 2026-12-09: Error range E1070–E1079 (assumed).

## Team

- models: small-signal stamps for all device models, expert
- solver: complex sparse solve, frequency loop, output, hard
- Contract: `tickets/065-ac-analysis/contract.md` (stamp interface).

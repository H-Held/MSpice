# 142 - Run report 1.1: time of each measurement

- Status: in-progress
- Difficulty: easy (one field per measurement, schema, docs, tests)
- Task: none
- Requested by: Henry (2026-12-14, for studio#014)
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/142-report-time-field
- Merge into: dev
- Needs: none
- Related: 054 (`.meas`, `.check`), 055 (report 1.0), 141 (`failure.time`), studio#014 (check results view: click on a row moves the cursor)
- Decision: none
- Version impact: Y

## Goal

Studio's check results view (studio#014) moves the waveform cursor to the
time of a measurement. Report 1.0 has no time, so Studio can do it only for
`find ... at=<t>` (it reads `at` from the netlist). Henry decided
2026-12-14: report 1.1 gets a time field, same meaning as `failure.time` in
141: the time the reported value belongs to.

## Requirements

- R1: `report_version` `"1.1"`. Each entry of `measurements` gets `time`
  (number, s, full precision) or `null`. All 1.0 fields unchanged (MINOR).
- R2: Meaning of `time` per function:
  - `find ... at=<t>`: `t`.
  - `max`, `min`: time of the first sample with that value (interpolated
    as the value itself is).
  - `trig ... targ ...`: time of the `targ` crossing (end of the measured
    interval; the cursor shows where the edge ends).
  - `avg`, `rms`, `pp`, `integ`, `duty`: `null` (value of a window, no
    single time).
  - value `null` (undefined, e.g. `targ not reached`): `time` `null`.
- R3: `docs/api/report.md` and `docs/api/report.schema.json`: field,
  meaning table of R2, version history line 1.0 -> 1.1. JUnit output
  unchanged.
- R4: Text output of `lohuwika run` (table) unchanged.

## Edge cases and errors

- `max`/`min` with a flat signal: first sample of the window.
- `trig`/`targ` crossing between samples: interpolated time, same as the
  one used for the value.

## Affected areas

- Measurement code (where `.meas tran` values are computed): return the
  time next to the value.
- Report writer of 055, `docs/api/report.md`, `docs/api/report.schema.json`.
- Tests of 055 (report) and 054 (measurements): new expected field.

## Out of scope

- Studio code (studio#014 follow-up uses the field).
- A trig time field (only the targ time; add later if needed).
- `lohuwika test` (141).

## Decisions and assumptions

- 2026-12-14: Henry: report 1.1 with a time field, same meaning as
  `failure.time` in 141.
- 2026-12-14: per-function meaning of R2 (assumed; trig/targ -> targ time,
  window functions -> null).

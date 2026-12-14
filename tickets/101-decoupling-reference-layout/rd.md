# 101 - Decoupling: manufacturer reference layout, per-pin assignment, DC-DC hot loop

- Status: blocked
- Difficulty: hard (extends 034; geometry relative to rotated footprints, new library field, DC-DC loop definition)
- Task: none
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/101-decoupling-reference-layout
- Merge into: dev
- Needs: 034 (`layout decoupling` with `[[decoupling]]` config on `dev`)
- Related: 033 (loops), 102 (apply the reference layout automatically), 106 (current peaks of ICs)
- Decision: none
- Version impact: Y

## Goal

Henry wants to define decoupling capacitors per pin (STM32 VDD pins, any IC,
DC-DC converters) and get distance and current loop measured. If the
manufacturer publishes a reference layout, LoHuWiKa must at least say so, and
compare the board with it.

## Requirements

- R1: `[[decoupling]]` (034) accepts a list of pins per IC: `power_pins =
  ["U1.1", "U1.24", ...]` with one cap each or a shared list; output per pin.
- R2: New config `[[hot_loop]]` for DC-DC converters: `ic`, `input_cap`,
  `switch_pin`, `gnd_pin`, optional `output_cap`, `inductor`. Measures the
  input hot loop (cap + to switch pin to gnd pin to cap −) and the output
  loop with area, length, vias and L estimate (033). Ratings like 034 R4,
  own thresholds in `[hot_loop_rules]` (default good ≤ 20 mm², ok ≤ 50 mm²,
  assumed).
- R3: Library field `reference_layout` (optional) per part: `source` (document
  name, revision, section, no copied figures), list of `{role, pin, offset_mm
  [x, y], rotation_deg, max_distance_mm}` relative to the IC footprint origin.
- R4: Hint: when the IC's library part has `reference_layout` and the
  config does not use it, finding `hint_reference_layout`: `<ic>: manufacturer
  reference layout available (<source>); compare with --reference`. Shown
  also without `--reference`. When the part has none: no hint.
- R5: `--reference`: for each role compare actual cap position with the
  reference position (after IC rotation and side): deviation in mm and
  degrees; finding `reference_deviation` when above `max_distance_mm`.
- R6: Compare mode (`--compare`) includes hot loops and reference deviations:
  smaller = `better`.

## Edge cases and errors

- `power_pins` names a pad that does not exist: exit 1, `error E1320: pad '<ref.pad>' not found on the board`.
- `[[hot_loop]]` with `switch_pin` not on the same net as the inductor: finding `hot_loop_net_mismatch`, loop still measured.
- `reference_layout` with a role not in the config: finding, not an error.
- Invalid `reference_layout` data: libcheck error with the existing invalid-field code.

## Affected areas

- `crates/lohuwika-layout` (decoupling module), `crates/lohuwika-libformat` (new field), `docs/api/layout.md`, `CHANGELOG.md`.

## Out of scope

- Moving parts (102). Changing 034 defaults.

## Decisions and assumptions

- 2026-12-11: Henry: hint at least, automatic use best (automatic use in 102).
- 2026-12-11: Hot loop thresholds 20/50 mm² (assumed, configurable).
- 2026-12-11: E1320 to E1329 reserved (assumed).

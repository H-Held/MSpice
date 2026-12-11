# 120 - SPICE import: diode `rs`, BJT `rb`, `re`, `rc`

- Status: in-progress
- Difficulty: medium (internal node per resistance, import and models, golden data)
- Task: none
- Requested by: Lucas (ultrasonic board simulation of 2026-12-11)
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/120-diode-bjt-series-resistance
- Merge into: dev
- Needs: none
- Related: 072 (LTspice import)
- Decision: none
- Version impact: Y

## Goal

Manufacturer models of diodes and transistors (SS34, 1N4148, MJD122) almost
always carry series resistances. `crates/mspice-spice/src/import/elements.rs`
accepts only `is n bv ibv nbv cjo m vj fc tt` (diode) and
`is bf br nf cje vje mje cjc vjc mjc fc tf tr` (BJT); a model with `rs` or
`rb` is rejected, so users must delete the values and lose accuracy at high
current.

## Requirements

- R1: Diode `.model` accepts `rs` (ohm, default 0): series resistance with
  an internal node when `rs > 0`, no extra node when `rs = 0`.
- R2: BJT `.model` accepts `rb`, `re`, `rc` (ohm, default 0), same rule.
- R3: Results match ngspice 45 within 0.5 % for: diode forward curve
  1 mA to 3 A with `rs = 0.05`, BJT output curve with `rb = 10`, `re = 0.5`,
  `rc = 1`.
- R4: A negative value is an import error with the element name and the
  parameter, like other invalid values.

## Edge cases and errors

- `rs` given on a diode with `bv`: breakdown current also flows through `rs`.
- `.op` (061) and `--fixed-step` use the same models.

## Affected areas

- `crates/mspice-spice/src/import/elements.rs`, device models in
  `crates/mspice-core`, `describe.rs`, docs of the supported parameters,
  golden data for the new cases.

## Out of scope

- `rbm`, `irb` (base resistance modulation), `.ac` (065).

## Decisions and assumptions

- 2026-12-11: found in the ultrasonic board simulation (MJD122, SS34),
  verified by reading the allowed lists in `elements.rs` on `dev` `8bc87d7`.

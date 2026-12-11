# 059 - Basic examples: RC, buck converter, LED PWM, op-amp

- Status: in-progress
- Difficulty: easy (netlists with checks, follows 054 syntax)
- Task: none
- Requested by: Henry
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/059-examples-basic
- Merge into: dev
- Needs: none
- Related: 054 (adds `.check` lines when merged), 073 (website screenshots), studio#013
- Decision: none
- Version impact: Z

## Goal

New users need working circuits to start from. Screenshots and the website
need them too.

## Requirements

- R1: `examples/rc-lowpass/`, `examples/buck-12v-to-5v/`,
  `examples/led-pwm/`, `examples/opamp-inverting/`: each `circuit.cir` and
  `README.md` (what it shows, command, expected values with numbers).
- R2: Every example runs with `mspice run` in under 10 s (release build,
  CI runner) and exit code 0.
- R3: Test `examples_run` runs every `examples/*/circuit.cir` and fails if
  one fails or a folder lacks `README.md`.
- R4: Only parts that `library/parts` or plain SPICE elements cover.
- R5: If 054 is on `dev` at merge time: each example has at least one
  `.meas` with `.check`. Otherwise README lists expected values only. `examples_run` fails if an example lacks `.check` once 054 is merged.

## Edge cases and errors

- Example needs a part that is missing: replace by plain SPICE model in the netlist, note in README.

## Affected areas

- `examples/` (new folders), `examples/README.md`, test in `crates/mspice-cli/tests/`.

## Out of scope

- ESP32 example (058). Engine changes.

## Decisions and assumptions

- 2026-12-09: Four examples chosen for website and screenshots (assumed).

# 050 - Reject non-finite NMOS, diode and LED parameters

- Status: in-progress
- Difficulty: easy (input checks, tests)
- Task: none
- Requested by: Henry (standing order, WORKFLOW.md "Cleanup ticket": bug found by 048)
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/050-finite-device-parameters
- Merge into: dev
- Needs: none
- Related: 048 (finding F15)
- Decision: none
- Version impact: Z

## Goal

`Circuit::nmos` accepts `k`, `vth` or `lambda` = NaN or infinity, `Circuit::pmos`
rejects them. A NaN parameter then gives NaN results or a Newton failure
instead of a clear error when the circuit is built. Same gap: `Circuit::diode`
(`is`, `vt` infinite) and the LED curve (`k`, `s`, `p` infinite).

## Requirements

- R1: `nmos` with a non-finite `k`, `vth` or `lambda` returns
  `Error::InvalidArgument` `invalid NMOS parameters` (same text as today for
  `k <= 0`), like `pmos`.
- R2: `diode` with a non-finite `is` or `vt` returns `invalid diode
  parameters`.
- R3: LED curve with a non-finite `k`, `s` or `p` returns `invalid LED curve
  parameters`.
- R4: Valid finite values give the same results as before (golden test and
  bench checksums unchanged).

## Edge cases and errors

- `vth` negative but finite: still accepted (depletion-like use, as today).
- SPICE import: a netlist value that parses to infinity now gives the error
  above where it was accepted (check the import error path keeps the line
  number).

## Affected areas

- `crates/mspice-core/src/sim/circuit/mod.rs`: checks in `nmos`, `diode`, LED.
- Tests: `crates/mspice-core/tests/` (new negative tests).

## Out of scope

- Other device checks, error texts of other devices.

## Decisions and assumptions

- 2026-12-08: rejecting non-finite values like `pmos` is the intended
  behaviour (assumed); the C++ engine had the same gap, it is gone.

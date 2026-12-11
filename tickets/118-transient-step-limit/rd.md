# 118 - Transient: fixed limit of 3 million steps stops long switching runs

- Status: in-progress
- Difficulty: easy (one constant, one option, error text, docs)
- Task: none
- Requested by: Lucas (ultrasonic board simulation of 2026-12-11)
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/118-transient-step-limit
- Merge into: dev
- Needs: none
- Related: 117, 119 (same file `transient.rs`, merge early)
- Decision: none
- Version impact: Y

## Goal

`transient.rs` (around line 1169 on `dev` `8bc87d7`) stops every run after
3 000 000 steps with `simulation failed: maximum step count exceeded`. The
limit does not depend on `.tran`, cannot be changed, and the text gives no
hint. Long switching runs (40 kHz bridge for seconds, DC-DC converters,
short circuit at a driver output) fail, ngspice computes the same netlists.

Repro (in this folder): `repro/r2_step_limit.cir` (40 kHz for 8 s, adaptive)
fails after about 2 s.

## Requirements

- R1: New option `mspice run --max-steps <n>` (`n` >= 1). Default: the larger
  of 3 000 000 and `100 * stop / max_step` (assumed; record the decision).
  `repro/r2_step_limit.cir` runs with the default.
- R2: The error names the limit, the time reached and the option:
  `maximum step count <n> exceeded at t = <time> s; raise it with --max-steps`.
- R3: `--max-steps 0` or not a number: usage error with exit code 2, text
  like the other numeric options.

## Edge cases and errors

- `--fixed-step`: the same option applies.
- Very large default (`stop / max_step` huge): no overflow (`u64`, saturating).

## Affected areas

- `crates/mspice-core/src/sim/circuit/transient.rs` (limit from config),
  the transient config, `crates/mspice-cli` (option, help), `docs/` CLI page,
  `CHANGELOG.md`.

## Out of scope

- Speed of the solver; other analyses.

## Decisions and assumptions

- 2026-12-11: found in the ultrasonic board simulation (`e09`, short
  circuit at the driver output), reproduced with `repro/r2_step_limit.cir`
  on `dev` `8bc87d7`.

# 029 - Stepwise engine: `advance_to`, snapshot, restore

- Status: in-progress
- Difficulty: hard (restructure of the transient loop, results must stay bit-identical, state capture must be complete)
- Task: ENG-11
- Requested by: Henry
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/029-stepwise-engine
- Merge into: dev
- Needs: none
- Related: ENG-10 (TASKS.md lists it as dependency only because both change `Circuit::run`; not a functional need, see Decisions), MSpice#007, #008, #011, #018 (same loop), MSpice#030, #031 (use this)
- Decision: none
- Version impact: Y

## Goal

Basis for shooting (#030) and the period cache (#031): run a circuit in
pieces, save its full state, go back to it.

## Requirements

- R1: Public type `Transient` in `mspice-core` holding state, linear solver, step size and result: `start(&Circuit, &Settings)`, `advance_to(t)`, `snapshot()`, `restore(&Snapshot)`, `result()`. `Circuit::run` becomes a wrapper around it.
- R2: Results bit-identical to Base: checksum of all 5 cases of `bench_circuits` equal; golden test and CLI golden test pass.
- R3: `advance_to` in 7 pieces of unequal length gives the same samples, bit for bit, as one run to the same end time. Piece ends are breakpoints, so the 7-piece run must equal a single run that has the same breakpoints (test builds that reference with `advance_to` calls on the same set of times through a one-piece call per segment is NOT the reference; reference = one `run` of a circuit with the same extra breakpoints, assumed).
- R4: `restore(s)` followed by the same `advance_to` calls reproduces the original samples bit for bit (state includes: node voltages, branch currents, device charges/history, step size, predictor history, event queue, time, RNG state of noise sources).
- R5: A `Snapshot` is cloneable, comparable by size (`size_bytes()`), and independent of the `Transient` after creation.
- R6: Performance: `bench_circuits` total instructions within 102 % of Base (callgrind setup of ticket 007), `snapshot()` of `bench_mos_bank_32` under 1 ms.

## Edge cases and errors

Codes E0350-E0359 reserved (assumed).

- E0350 `advance_to: time <t> is before current time <t0>`.
- E0351 `restore: snapshot belongs to another circuit`.
- E0352 `advance_to called before start`.
- E0353 `advance_to: simulation failed at t=<t>: <engine message>`; after it the state stays at the last accepted step and `restore` still works.
- `advance_to(t)` with `t` equal to current time: no-op, no sample.

## Affected areas

- `crates/mspice-core/src/sim/circuit/transient.rs`, `mod.rs`: split of `run`.
- `docs/` explain texts E0350-E0353, rustdoc examples (doc tests), `CHANGELOG.md`, `docs/TASKS.md` row ENG-11.

## Out of scope

- `set_level` for digital inputs (SIL-01), CLI options, new numerics.
- Event location (ENG-10).

## Decisions and assumptions

- 2026-12-03: ENG-10 is not a functional prerequisite; the TASKS.md dependency only avoids merge conflicts in `Circuit::run`. Whoever merges second rebases (assumed; no ticket for ENG-10).
- 2026-12-03: piece ends are breakpoints, so bit-identity in R3 holds against a run with the same breakpoints (assumed; a free-running run has no breakpoint at piece ends and cannot be identical).

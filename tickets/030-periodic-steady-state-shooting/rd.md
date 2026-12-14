# 030 - Periodic steady state by shooting

- Status: ready
- Difficulty: expert (Newton on the period map, Jacobian by differences, convergence limits)
- Task: ENG-13
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/030-periodic-steady-state-shooting
- Merge into: dev
- Needs: LoHuWiKa#029 (done): `Transient` with `snapshot`/`restore` on `dev`
- Related: LoHuWiKa#018 (period estimate), LoHuWiKa#031 (keeps `Phi`)
- Decision: none
- Version impact: Y

## Goal

Reach the periodic steady state without simulating the whole start-up.

## Requirements

- R1: CLI `lohuwika run --shoot <period_s>|auto [--shoot-iter <n>] [--shoot-tol <rel>]`. `auto` takes the period from LoHuWiKa#018 detection on `--steady <probe>` (needed, else E0361).
- R2: Newton on `x - Phi(x) = 0`, `Phi` = state after one period starting at `x`. Jacobian by finite differences or Broyden updates. Defaults: 20 iterations, `shoot-tol` 1e-6 (max over states of `|x - Phi(x)| / (abstol + reltol*|x|)` <= 1).
- R3: After convergence the run continues from the found state: samples of the first period equal one period of the periodic solution; CSV starts at t = 0 unchanged for the start-up it skipped (documented: it contains the shooting period onward; header comment line `# shooting: ...`).
- R4: `Phi` (state-transition matrix of the last iteration) is returned by the API (`ShootResult { x0, phi, residual, iterations }`) for LoHuWiKa#031.
- R5: Acceptance: buck converter test circuit: shooting result vs a long transient (settled) at 20 sample points of the last period: within the profile tolerance (`reltol` 1e-3, `abstol` 1e-6) ; runtime of both recorded in `SUMMARY.md`.

## Edge cases and errors

Codes E0360-E0369 reserved (assumed).

- E0360 `shooting: no convergence after <n> iterations, residual <r>`.
- E0361 `--shoot auto needs --steady <probe>`.
- E0362 `shooting: period must be > 0`.
- E0363 `shooting: circuit has no periodic solution near the start (period map singular)`.
- Circuit that is not periodic (DC): converges immediately, one period of constant values.

## Affected areas

- `crates/lohuwika-core/src/`: new `shooting.rs`; `crates/lohuwika-cli/src/lib.rs`; explain texts; `CHANGELOG.md`; `docs/TASKS.md` row ENG-13.

## Out of scope

- Free-running oscillators with unknown period (only if `auto` finds it), cache (#031), harmonic balance.

## Decisions and assumptions

- 2026-12-03: output starts at the shooting state (assumed).

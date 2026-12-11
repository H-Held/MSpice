# 061 - Progress

Updated: 2026-12-11 09:50 UTC

## State

Engine (`Circuit::operating_point`, shared start code), import (`.op`), CLI (`.op` CSV, `--op-out`, E1040), docs and tests done. Full run next.

## Next step

Full test run incl. golden data, clippy, SUMMARY, merge.

## Decisions and assumptions

- 2026-12-11: the engine has no gmin or source stepping. The transient start
  always uses pseudo-transient continuation (backward-Euler steps at frozen
  t = 0, h from 1e-9 to 1e6). `.op` uses exactly this code (R4: same values,
  bit for bit). R3 notice: a direct Newton solve is tried first; only if it
  fails: `notice: op converged with pseudo-transient continuation`. Eval C5
  names "gmin stepping"; the aid is named as it is.
- 2026-12-11: direct Newton try = one backward-Euler step with h = 1e6 at
  frozen t = 0 on its own engine (so the continuation stays bit-identical).
- 2026-12-11: E1040 "last residual" = largest scaled Newton update
  `|dx| / (abstol + reltol |x|)` of the last iteration (computed only on the
  failure path, no cost in the step loop); node = its unknown, or the probe
  name of a branch current.
- 2026-12-11: singular matrix (C6) keeps the engine text
  `simulation failed: MNA singular or ill-conditioned matrix`; the transient
  adds `(t=.., dt=..)` from its step loop, `.op` has no step loop.
- 2026-12-11: `.op` alone gets the `.tran` Newton control (`newton_max` 10 etc.
  when adaptive), so it equals the start of the same netlist with `.tran`.
- 2026-12-11: `--op-out` also works without `.op` in the netlist (no new
  error code). `.op` with arguments: import error. `.op` with `.meas` and no
  `.tran`: the existing "no .tran directive" error.
- 2026-12-11: C4 uses five golden-case circuits (`models_operating_point`,
  `sf_tt_recovery`, `sf_npn`, `sf_gmin`, zener) with `operating_point` on;
  values are bit-identical, checked against 1e-9 relative as R4 asks.
- 2026-12-11: C5/C7 circuit: `B1 x 0 i=atan(v(x)-5)` with 1 MOhm: Newton from
  0 V diverges. With `C1 x 0 1u` the continuation converges (C5), without
  capacitor it cannot (C7).
## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems

None.

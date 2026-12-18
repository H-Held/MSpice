# 163 - Progress

- Base commit: `7e19b86` (`dev`: 165 merged, lock 166).
- Work part by part (rd.md: `ticket/163-compiled-solver-all-parts--<part>`).

## R2: fallback reasons (2026-12-18, before part 1)

Counted with `run --timing`, field `fallback`. Settings of `lohuwika run` everywhere
(golden and core circuits: compiled, adaptive trapezoid with predictor; their own
settings would only count the settings reasons).

| Source | Circuits with a transient | Compiled | Fallback reasons |
|---|---|---|---|
| Netlists in the repository (examples, `scripts/bench` with suite50, CLI test data, SPICE fixtures, ticket repros), with `--library` | 87 | 80 | `operating point retries` 4, `pin drivers` 2 (co-simulation examples), `breakpoints` 1 |
| Library tests (`library-test library`, transient tests) | 14 | 0 | `operating point retries` 14 |
| Golden cases (`engine-golden`, 73) | 73 | 62 | `gate driver or LED strand` 9, `breakpoints` 1, step limit of the test 1 |
| All circuits of the `lohuwika-core` tests (golden included) | 276 | 225 | `gate driver or LED strand` 35, `breakpoints` 6, `saturating inductor` 1, errors of the test settings 9 |
| One small circuit per library part with a switch or a BJT (written for the count) | 7 | 3 | `Early effect` 2 (`generic_npn`, `generic_pnp`), `driven source or settling switch` 2 (`generic_switch`, `generic_comparator`) |

- `operating point retries` is checked first: every circuit with a library part had it and
  it hid the other reasons. After part 1 (same count): library tests 14 of 14 compiled,
  netlists 83 of 87 (`pin drivers` 2, `breakpoints` 1, `structurally singular matrix` 1:
  `library_parts/esr.cir`).
- No hit: `fixed step`, `integration method` (no netlist sets `--fixed-step` or
  `.options method`), `step doubling`, `solver option`, `step log`, `no extrapolated start`.
- `gate driver or LED strand` and `saturating inductor`: only the Rust API of
  `lohuwika-core` builds them (C++ port tests); no netlist, library part or co-simulation
  makes them.

Order of work (assumed): by circuits a user can write.

1. `operating point retries` (every library circuit).
2. `driven source or settling switch`, `Early effect` (library switch, comparator, BJT).
3. R4 formulas.
4. `breakpoints`; `gate driver or LED strand` and `saturating inductor` (Rust API only).
5. Settings reasons and `pin drivers`: no hit, fallback with note (R2).

## Part 1: operating point retries (`--op-retry`)

- 2026-12-18: the compiled continuation repeats a failed step 10 times shorter, as the
  general one (`OP_RETRIES`, `OP_STEP_MIN` shared). Difference: the general solver retries
  only after a Newton failure, the compiled `step` gives no reason; any failure is retried.
- Check tool for R3: `--at-times` of `ticket/162-compiled-solver--check-old-engine`
  (old engine on the time points of a binary table) ported to `7e19b86`, not committed;
  script: run the new binary with `--format bin`, write its times as `LHWKTAB1`, run the
  old engine on them, compare every `v(...)` column. Limit: `10 * (reltol * max |v| +
  abstol)` with the defaults `reltol` 1e-4, `abstol` 1e-8.
- R3 part 1: `library_parts/motors.cir` 4.1e-7 of the limit, `rc.cir` 1.0e-7, `signal.cir`
  4.4e-8, 50 library capacitors 2.4e-7. Check of the check: `rc.cir` with 10.1 uF against
  10 uF: 3.7 times the limit (fails, as it must).
- R5 part 1: 50 RC stages with `generic_capacitor`, `.tran 100n 20m`, `solve_s`, one core
  (`taskset`), 11 runs, median: 0.207 s against 0.931 s on `dev` `2f52635` (4.5 times).
  Unpinned runs on a busy laptop scattered by 2 times; only pinned runs count.
- No circuit of the repository needs a retry, in neither solver (counted with a print in
  both loops: 0). The test checks the fallback and the values, not the retry path.
- `esr.cir`: current source into `generic_capacitor +esr`: `structurally singular matrix`
  (also before part 1, hidden). The pivot order must hold for all six sampled step sizes;
  at the smallest (`1e9 * 2 / max_step`) `ca * C` takes all bits of the series
  conductance. Plain SPICE `I - C - R - V 0`: same. Stays a fallback (safe, never wrong).

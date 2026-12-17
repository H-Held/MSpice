# 162 - Compiled solver: netlist to machine code, always on

- Status: in-progress
- Difficulty: expert (generated code, `unsafe`, numerics)
- Task: ENG-20
- Requested by: Henry
- Locked by: DennisPockrandt (Claude Code)
- Base: dev
- Branch: ticket/162-compiled-solver
- Merge into: dev
- Needs: 161 (done)
- Related: 008, 018, 160, 163, 164, 165, 167
- Decision: none
- Version impact: Y

## Goal

`lohuwika run` translates every circuit into machine code before the run and then only
executes it. Henry (2026-12-17): always compile, because translating is so cheap. The
user needs no compiler and no option. Finished code exists on a reference branch.

## Findings

Measured 2026-12-16 on a Ryzen 9 9900X3D, Windows 11, release build, against `dev`
`ee0ae70`. Suite: `scripts/bench/suite50` (25 short and 25 long netlists), on the
reference branch. Its second independent review is not finished: factors are
intermediate values, measure again before quoting them.

Reference branch: `ticket/162-compiled-solver--reference` (`bd9c713`, contains 161).

| | Windows | Linux, 4 CPUs |
|---|---|---|
| long circuits, wall time | 10.5 times (6.6 to 26.5) | 9.3 times (5.9 to 24.7) |
| short circuits, computing | 3.0 times | 2.8 times |
| short circuits, wall time | 1.8 times, none slower | 3.2 times, none slower |

### Why always compile

- Translating to machine code costs 0.2 ms (median), at most 1.9 ms. Planning before
  it (pivot order, operation list) costs 0.4 to 11 ms and is needed in both ways.
- Gain against the same plan run as a table: solving 1.30 times on long circuits (0.92
  to 1.51), no difference on short ones. So no estimate "compile or not" is needed.
- An earlier C++ version needed an external compiler, which took much longer. Here the
  program writes the few needed instructions itself.

### How it works

Files in `crates/lohuwika-core/src/sim/circuit/compiled/`:

1. `mod.rs` `build`: every device adds terms `coefficient * symbol` to matrix and right
   side. Each symbol has a level: `CONST` (fixed), `PREP` (step size or switch changed),
   `STEP` (new time step), `ITER` (new Newton iteration).
2. `lu.rs`: one fixed pivot order (Markowitz) for the whole run. Six random samples of
   the values check that each pivot is usable. Result: a list of statements
   `dst = finish(sum coef * m[slot] - sum m[a] * m[b])`. Each statement goes to the
   earliest level it can run in. This saves most of the work: constant parts are
   never computed again.
3. `code.rs`: statements become scalar SSE2 machine code (x86-64), or a table for other
   systems. Both give the same bits: no FMA, fixed order of additions. Memory pages
   are writable first and executable afterwards, never both.
4. `devices.rs`: equal device types (diode junctions, MOSFETs, charges) lie side by side
   and are computed four at a time; AVX2 is chosen at run time, SSE2 gives the same bits.
5. `run.rs`: the same step control as `transient.rs`. After each solve the residual of
   every equation is checked. If the fixed order does not hold, this step is solved
   again with free pivoting.

`Settings::compiled` switches it on; only the CLI sets it. Unsupported circuits run on the
general solver, `--timing` names the reason in `fallback`. List: 163.

### Checks already done

- Windows: 1512 tests pass, the only failure is the sporadic test of 168. `fmt` and
  `clippy` clean. Linux (commit `2c47a99`): 1516 pass, 4 fail because the container has no browser.
- Same bits for machine code and table, SSE2 and AVX2, all thread counts: 50 of 50.
- `engine-golden/cli/rc_ok.csv` byte-identical. Other results differ from the general
  solver in the last digits, because the exact device derivatives take other Newton paths.
- Accuracy at equal time points: branch `ticket/162-compiled-solver--check-old-engine` (`e0919dc`) runs
  the old engine on the time points of the new one (`--at-times <table.bin>`). 48 of 50
  circuits checked, no signal more than 0.5 % worse against a finer reference. Not
  checked: `smps_l1`, `smps_l2` (reference run too expensive, see 160).
- This method found a real bug: a remembered source event skipped an edge when a period
  was reached just before its end (12 of 50 circuits). Fixed with `NextEvent`, with test.

### Open points

- Merge with `dev` `8c036e0` conflicts in `CHANGELOG.md`, `crates/lohuwika-cli/src/lib.rs`,
  `crates/lohuwika-core/src/sim/circuit/mod.rs` and `transient.rs`. Every change of
  `transient.rs` since `ee0ae70` must also reach `compiled/run.rs`.
- Commit `f641931` and later: not run completely on Linux.
- No independent review yet.

## Requirements

- R1: `lohuwika run` uses the compiled solver for every circuit it supports, without an
  option. Nothing asks the user and nothing needs a compiler.
- R2: Golden data unchanged, all existing tests pass unchanged.
- R3: Same bits: machine code and table, SSE2 and AVX2, every `--threads` value.
- R4: At the time points of the new run no signal is more than 5 % worse (nRMS against a
  10 times finer reference) than the general solver, on suite50 without `smps_l1`, `smps_l2`.
- R5: Long class of suite50 at least 8 times faster than `ee0ae70` (wall time, geometric
  mean, median of 5), no circuit of suite50 slower than the general solver by more than 5 %.
- R6: Unsupported circuit: general solver, same result as Base, reason in `--timing`.
- R7: If the system refuses executable memory: the table runs, no error.
- R8: An independent reviewer checks every `unsafe` block. Report in `docs/reviews/`.

## Edge cases and errors

- Circuit without unknowns, singular matrix, Newton failure: same error text and exit
  code as Base.
- CPU without AVX2: SSE2 path. Non-x86-64: table.
- Very large circuit (`program too large`): general solver.
- Planning must not explode: 200 op-amp stages needed 0.38 s planning for 0.98 s solving.
  Record the planning time for circuits above 5000 unknowns in `SUMMARY.md`.

## Affected areas

- `crates/lohuwika-core/src/sim/circuit/compiled/` (new), `table.rs`, `spill.rs`, `settings.rs`,
  `mod.rs`, `transient.rs`.
- `crates/lohuwika-cli/src/`, `docs/api/timing.md`, `CHANGELOG.md`, `docs/TASKS.md`.

## Out of scope

- New device types in the compiled solver (163), several cores (008), larger steps (164).
- The format of the result file is on the same branch; 165 decides and finishes it. Either
  ticket may merge it, `convert` and `--format bin` included (assumed).

## Decisions and assumptions

- 2026-12-17: always compile, no option (Henry). `LOHUWIKA_CODE=table` and
  `LOHUWIKA_SIMD=base` stay as undocumented switches for tests.
- 2026-12-17: changed last digits are no change of golden data, because `rc_ok` and
  all golden cases stay identical (assumed).
- The order for this work wanted 50 times. Not reached: time per step is spread over matrix
  (20 to 40 %), devices (15 to 55 %), residual check (15 to 30 %), acceptance (5 to 15 %).
  More needs fewer steps (164) or fewer repeated calculations (018, 030, 031, 167).

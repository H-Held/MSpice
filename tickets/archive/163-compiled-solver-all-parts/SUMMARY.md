# 163 - Summary

- Result: done with R1 to R3 and R5. R4 (formulas in the machine code) moved to its own
  ticket 192 (Henry, 2026-12-18, option A of
  [the decision](../../../decisions/closed/2026-12-18-163-formulas-in-compiled-code.md)).
- Merged into: `dev` in parts: part 1 `a0d8414`, parts 2 to 5 `0b206a1`, parts 6 to 8
  `f2b572c`.
- Version impact: Z (faster, same results within R3)
- Last complete progress: commit `f2b572c`, `tickets/163-compiled-solver-all-parts/PROGRESS.md`
  (removed here; R2 table, measurements and tests per part are there).

## What runs compiled now

| Part | Fallback before | R3 (share of the limit, worst) | R5 (one core, median) |
|---|---|---|---|
| 1 operating point retries | `operating point retries` | 4.1e-7 | 50 RC with library capacitors 4.5 times |
| 2 settling switches | `driven source or settling switch` | 2.1e-7 | 50 switches 2.9, 50 comparators 2.2 times |
| 3 Early effect | `Early effect` | 9.9e-7 | 50 NPN stages 4.9 times |
| 4 LED strands | `gate driver or LED strand` | in limit (test) | 50 strands 3.3 times |
| 5 saturating inductors | `saturating inductor` | in limit (test) | 50 inductors 6.2 times |
| 6 `method=euler` | `integration method` | 9.3e-7 | 3.0 to 4.7 times (suite50) |
| 7 breakpoints | `breakpoints` | 5.1e-12 | one repository netlist 1.5 times (not a part) |
| 8 gate drivers | `gate driver or LED strand` | in limit (test) | 50 drivers 3.1 times |

R2, left as fallback with a note (no hit in the repository, or cannot be built today):
`--fixed-step`, `method=gear`, coupled saturating inductor, `pin drivers` (2 co-simulation
examples), `structurally singular matrix` of `library_parts/esr.cir` (also plain SPICE).

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-18 | Order of parts by circuits a user can write | R2 count: every library circuit needed part 1 |
| 2026-12-18 | Henry: R4 as own ticket 192, tape moves to `lohuwika-core` | public API across crates |

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked` per part (see PROGRESS at `f2b572c`) | pass, CI Linux and Windows green per merge |
| full run after cleanup 184 on `dev` `3472733` + 184 | 1677 passed, 0 failed, 14 ignored |

## Test changes

TC-163-1 (`early_effect_runs_on_the_general_solver_with_the_same_bits`, see
`docs/TEST_CHANGES.md`).

## Not verified, open points

- R4: ticket 192. `--fixed-step`, `method=gear`, `pin drivers`: fallback until a user circuit
  needs them.

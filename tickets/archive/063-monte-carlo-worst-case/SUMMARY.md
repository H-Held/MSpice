# 063 - Summary

- Result: done. `.tol`, `lohuwika run --mc <n> [--seed <s>]` and `--wc` (corners up to
  1024, else sensitivity method); statistics per measurement and yield of the checks.
  Docs: `docs/api/tolerance.md`.
- Merged into: `dev`
- Version impact: Y (new directive, options, error codes; engine API `netlist::tolerances`,
  `lohuwika_math::random`)
- Last complete progress: none, work done in one session.
- Base commit: `46afb11` (lock on `dev`, 062 merged).

## How

- `lohuwika-math` `random.rs`: SplitMix64, `uniform`, `gauss` (Box-Muller with the own
  `ln`, `cos`), `mean_sigma`. Integer steps and own maths: same bits on every system.
- `lohuwika-spice` `netlist/tolerance.rs`: `tolerances(flat)` reads `.tol` and finds every
  R, C, L with a number as value; `Toleranced` gives Monte Carlo values, corners,
  sensitivity runs and the final corners, and `apply` writes values into a copy of the flat
  netlist (shortest exact text, `{:e}`).
- `lohuwika-cli` `step_cmd.rs`: the runner of 062 now takes either stepped parameters or
  element values (`Vary`); the netlist is flattened once, each run builds from a copy.
  `measure_cmd::report_tolerance` writes the statistics table and the yield.

## Decisions and assumptions

| When | What | Why |
|---|---|---|
| 2026-12-18 | Generator SplitMix64, own code (rd: `rand_chacha` or PCG, assumed) | no new dependency; integer only, same bits on Windows and Linux; test pins the bits |
| 2026-12-18 | Gauss: a draw with value not positive is drawn again, else not truncated | a part never has a negative value; with percent = 3σ below 100 % it is rare |
| 2026-12-18 | First CSV column `run` (062: `step`) | the runs are not steps of a parameter |
| 2026-12-18 | Yield: runs that pass every check, failed runs count as not passed; per check its own yield in the table | rd R4 names one yield; per check shows which limit fails |
| 2026-12-18 | No table per run, only statistics | 1000 runs would give 1000 tables; the measurement of each run is not written (open point) |
| 2026-12-18 | Sensitivity: slope from the upper edge only, per measurement one corner up and one down, duplicates once | rd R3 "one run per element plus final corners"; 11 elements, 1 measurement: 14 runs (C10: ≤ 24) |
| 2026-12-18 | E1063 for `.tol` syntax, percent outside [0, 100), a target twice; E1064 for `--wc` sensitivity without `.meas` | codes free in E1060 to E1069; without measurement no slope |
| 2026-12-18 | `.tol` changes nothing and is not checked without `--mc` / `--wc` | a plain run stays as before |
| 2026-12-18 | Toleranced: R, C, L with a number as value, also inside subcircuits (flattened name); not parts of a library | parts have their own model; rd names elements |
| 2026-12-18 | Progress: a line `run <i>/<n>:` only before the messages of a run | 100 000 progress lines would hide the result |
| 2026-12-18 | Not with `.step` and the options 062 refuses | nesting `.step` and `--mc` is not in rd |

## eval.md checks

| # | Result |
|---|---|
| C1 | pass: `monte_carlo_divider` (`--mc 1000 --seed 1`: mean 4.99977 V, min 4.95404, max 5.04833) |
| C2 | pass on Linux: `seed_decides_the_values` (same seed, `--jobs 1` and 4: same bytes); bits of `uniform`/`gauss` pinned in `same_bits_everywhere` for the Windows CI |
| C3 | pass: `seed_decides_the_values` (seed 8 differs from 7) |
| C4 | pass: `worst_case_corners` (4 corners, min 4.95, max 5.05 within 0.001) |
| C5 | pass: `yield_below_all_runs_fails` (yield 658/1000, exit 3) |
| C6 | pass: `capacitor_default_tolerance` (C1 0.9 µF and 1.1 µF) |
| C7, C8, C9 | pass: `tolerance_errors` (E1060, E1061 for 0, 100001, x; E1062) |
| C10 | pass: `worst_case_sensitivity` (11 resistors, method sensitivity, 14 runs; min and max equal the exact extremes within 1e-4 V) |
| C11 | pass: `monte_carlo_divider` (limits 4.9 to 5.1: `100/100`, exit 0) |
| C12 | pass: `monte_carlo_divider` (columns `r1`, `r2`) |
| C13 | pass: `zero_tolerance_keeps_the_value` |
| C9 of 062 | pass: suite50 `same` against `71234ab`: 50 of 50 (no `.tol` path change) |

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | 1713 passed, 0 failed, 14 ignored |
| `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` (Rust 1.100) | pass |
| `cargo test -p lohuwika-math --lib random` (after the bit pin) | 4 passed |

## Test changes

None (new test file `crates/lohuwika-cli/tests/tolerance.rs`, unit tests in
`tolerance.rs` and `random.rs`).

## Not verified, open points

- C2 on Windows: the bits of `uniform` and `gauss` are pinned in `same_bits_everywhere`;
  the Windows CI run of the merge shows it.
- Four runs at once in the AVX2 lanes (Findings): not tried.
- Measurements of each run are not written (only statistics); a column per measurement in
  the CSV would need a second table format.

# 006 - Progress

Updated: 2026-12-08 11:30 UTC

## State

Code, tests, docs done. All checks pass on Linux. Base: `dev` `a5bd45b`
(code `296d788`). Ticket `paused`, lock released: Henry's order is 007 first,
then 006 (both change `linear_solver.rs`), and 007 waits for decision
2026-12-08-007.

## Next step

After 007 is on `dev`: lock again, merge `dev` into this branch (conflicts in
`linear_solver.rs`: sparse path must use the sparse `original` and
`solve_in_place` of 007), run all tests, measure C9/C9b again against the new
Base, then merge (`SUMMARY.md`, archive, board, TC-006-1 board row,
CHANGELOG, TASKS).

## Design

- `crates/mspice-core/src/sim/sparse_lu.rs`, own code, no dependency.
- Column order: minimum degree on `A + A^T` (explicit elimination graph).
- `analyze`: left-looking LU (Gilbert-Peierls), threshold partial pivoting,
  diagonal kept while `>= 0.1 * max` of its column (`PIVOT_TOL`). Explicit
  zeros stay in the structure. Singular: no pivot `>= 1e-20` (as dense LU).
- `refactor`: same pivot order and structure, no graph search. Bad pivot:
  `< 0.01 * max` of its column (`REFACTOR_TOL`), `< 1e-20`, or not finite.
- `LinearSolver`: new pattern or bad pivot -> analysis (`symbolic_analyses`);
  analysis fails -> dense LU (`sparse_fallbacks`).
- `Auto`: sparse for `n >= SPARSE_N_MIN` (8) and density `<=
  SPARSE_DENSITY_MAX` (0.2). `Klu`: always sparse. `prefer_sparse = false`:
  dense (unchanged).
- Stats: `sparse_symbolic_analyses`, `sparse_fallbacks`, `backend` `sparse-LU`.

## Measurements

Callgrind, Docker `rust:1.100-slim-bookworm`, total Ir, ratio branch / Base.

| Case | Ratio | Limit |
|---|---|---|
| bench_rc_ladder_10 | 1.008 | 1.02 (dense, n 12, density 0.23) |
| bench_rc_ladder_100 | 0.369 | 0.40 |
| bench_diode_chain_20 | 0.620 | 1.02 |
| bench_mos_bank_4 | 1.008 | 1.02 (dense, n 8, density 0.33) |
| bench_mos_bank_32 | 0.508 | 0.60 |

The 0.8 % in the dense cases: density count of the stamp mask per factor
(`sparse_pays_off`).

Thresholds. Golden circuits in the engine, Klu forced vs dense (one test
process): sparse 0.35 to 0.61 for `n >= 23`, 0.72 to 0.80 for `n` 8 to 12,
0.80 to 1.01 below. Forced sparse moves the two `solver_bjt_*params*` circuits
(n 6) by 4.6e-6 relative against dense (R4b limit 1e-6): sensitive circuits,
dense LU itself differs by 5e-9 from C++ on Linux. Random patterns
(`LinearSolver` refactor plus solve, wall time, min of 5): sparse/dense 0.50
to 0.96 up to density 0.2 and `n <= 32`; 1.2 to 4.2 for density over 0.3 or
`n >= 48` at density 0.12 to 0.15 (fill-in). Hence `N_MIN` 8, `D_MAX` 0.2.

## Eval checks

| # | Result |
|---|---|
| C1 | pass: `cargo tree --locked -p mspice-core -e normal,build` same output (only path differs), no dependency |
| C2 | pass: `pattern_change_triggers_new_analysis` |
| C3 | pass: `bench_rc_ladder_100` `backend` `sparse-LU` (R4b test: 4 golden circuits sparse) |
| C4 | pass: `auto_uses_dense_below_n_min_dense_backend_and_dense_pattern` |
| C5 | pass: 235 matrices (n 5 to 500, zero diagonals, MNA-like with branch rows), worst residual 1.31e-16 |
| C6 | pass: temporary copy, `l_val[0] *= 1.001` after analyze: test fails, e.g. `matrix 0 (n=18, kind 0): residual 3.56e-8` |
| C7 | pass: golden 69/73 as Base, same 4 Linux cases, same values; `git diff` no golden file; TC-006-1 row |
| C8 | pass: temporary copy without the pin of `bench_rc_ladder`: `bench_rc_ladder_100: sparse_symbolic_analyses = 1, reference Some("0")`. `backend` differs too; the test compares `sparse_symbolic_analyses` first |
| C8b | pass: 73 circuits, 4 `sparse-LU` |
| C8c | pass: temporary copy, diagonal pivot without threshold: `bench_mos_bank_32: newton_iterations sparse 16654, dense 16653` |
| C9 | pass (table) |
| C9b | pass: one process per golden circuit (temporary copies with an `ONLY_CASE` filter; branch with `Auto`), max 1.0113 (`correctness_led_ladder1`, dense), 0 over 1.02; sparse circuits: `bench_rc_ladder_100` 0.367, `correctness_led_ladder6` 0.469, `bench_mos_bank_32` 0.508, `bench_diode_chain_20` 0.618 |
| C10 | pass: temporary copy `Auto` -> dense: `bench_rc_ladder_100` 1.000 |
| C11 | pass: `bad_pivot_counts_analysis_and_fallback` (1e-6 pivot: analyses +1; no pivot over 1e-20: analyses +1, fallbacks +1) |
| C12 | pass: `singular_matrix_with_default_backend` |
| C13 | pass: `nan_and_wrong_size_report_the_messages` |

## Decisions and assumptions

- 2026-12-08: `LinearBackend::Klu` = always own sparse LU, dense only as
  fallback (before: dense LU). The name asks for sparse LU.
- 2026-12-08: `N_MIN` 8 and `D_MAX` 0.2 from the measurements above.
- 2026-12-08: R4b through a thread-local backend override in the `run` helper
  of `golden.rs`: same circuits, no copy of the 73 builders.
- 2026-12-08: C9b per circuit in its own process (eval: "or one run per
  circuit"): in one long test process the heap state moves small circuits by
  up to 3 % (`models_led_curveA_1`: 2.9 k of 4.0 k extra Ir in `_int_malloc`).

## Rejected approaches

- `SparsePlan` as default: Henry's choice (rd).
- Fill guard (dense when `nnz(L+U)` large): not in R2, density limit enough
  for MNA.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (Linux) | 630 passed, 1 failed, 4 ignored |
| same on Base `296d788` | 621 passed, 1 failed, 4 ignored |
| `cargo test --release --locked -p mspice-core --test golden` | 2 passed, 1 failed (`all_golden_cases_match_cpp_engine`, same 4 Linux cases as Base) |
| `cargo test --release --locked -p mspice-core --test sparse_lu` | 7 passed |
| `cargo clippy -p mspice-core --all-targets --locked -- -W clippy::all` | only the 4 `needless_range_loop` of Base in `transient.rs` (fixed by 007) |
| `cargo fmt --all --check` | pass |

## Test changes

- TC-006-1: golden cases pin `LinearBackend::Dense` (commit with trailer
  `Test-Change: TC-006-1`, row in `docs/TEST_CHANGES.md`). Board row at merge.

## Open problems

- Windows not run.
- `cargo clippy --workspace -- -D warnings` red with local clippy 1.97 on Base
  already (see 007 PROGRESS).

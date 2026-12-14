# 006 - Own sparse LU as default solver

- Status: ready
- Difficulty: expert (numerics, pivoting, fill-in, speed limits)
- Task: none
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/006-sparse-lu
- Merge into: dev
- Needs: none
- Related: LoHuWiKa#007 (same file `linear_solver.rs`), LoHuWiKa#008 (parallel factor builds on this), LoHuWiKa#001 (golden data on Linux)
- Decision: none
- Version impact: Y

## Goal

Profile of `dev` `86a1476` (callgrind, Linux, 2026-12-02): dense LU
(`dense_factor`) takes 37-39 % of all instructions, `solve` another 14-19 %.
Default `LinearBackend::Auto` is dense LU, because KLU of the C++ engine was not
ported. MNA matrices are almost empty. Own sparse LU in Rust, no new
dependencies, as default for larger matrices.

## Requirements

- R1: New sparse LU in `crates/lohuwika-core/src/sim/`. Own code, no new crate
  dependency. Symbolic analysis with fill-reducing ordering once per sparsity
  pattern. Numeric refactor reuses it while the pattern stays the same. Partial
  or threshold pivoting. Bad pivot: new analysis, then dense LU as last
  fallback.
- R2: `LinearBackend::Auto` (default) uses the sparse LU only when it pays
  off: `n >= N_MIN` and density (stamped entries / `n^2`) `<= D_MAX`, else
  dense LU. `N_MIN` and `D_MAX` chosen by measurement, constants, documented
  in code comment and `docs/`. `LinearBackend::Dense` and `LinearBackend::Plan`
  keep their behaviour.
- R3: Accuracy: unit test against dense LU on at least 200 random sparse
  matrices, `n` from 5 to 500, also with zero diagonal entries that need
  pivoting. Relative residual `|Ax-b| / (|A| |x|) <= 1e-12` for every matrix.
- R4: Golden test stays the check against the C++ engine: every golden case
  that uses `Auto` today sets `linear_backend: LinearBackend::Dense`
  explicitly. Golden data and limits (1e-9) unchanged. No case fails that
  passes on Base on the same machine and linker. This edit of `golden.rs` is
  test change `TC-006-1` (row in `docs/TEST_CHANGES.md`, commit trailer
  `Test-Change: TC-006-1`), approved by Henry 2026-12-02.
- R4b: New test: every golden circuit with default `Settings` (sparse LU
  where `Auto` chooses it) against the same circuit with `Dense`. Equal
  `samples`, `accepted`, `rejected`, `newton_iterations`, `matrix_reuses`.
  Every value: relative error `<= 1e-6` or absolute error `<= 1e-12`.
- R5: Speed, counted in instructions (callgrind, Linux, setup in `eval.md`),
  compared with Base on the same machine: `bench_rc_ladder_100` at most 40 %,
  `bench_mos_bank_32` at most 60 %. These limits hold only for these fixed
  inputs. For every other input the rule is "not slower": no case of
  `bench_circuits` and no case of the golden test above 102 % of Base.
- R6: Stats: `backend` is `sparse-LU` when the sparse LU factored the
  matrices. `sparse_symbolic_analyses` and `sparse_fallbacks` count analyses
  and fallbacks to dense LU (today always 0).

## Edge cases and errors

- Singular matrix: `Error::Solver` with the text
  `MNA singular or ill-conditioned matrix`, as today.
- NaN or infinity in the matrix: `Error::Solver` with the text
  `MNA has NaN or infinite coefficients`, as today.
- Wrong sizes: `Error::InvalidArgument` with `invalid MNA matrix dimensions`,
  as today.
- Pattern changes between steps (switch, new stamp): new symbolic analysis, no
  wrong reuse.
- A failing factor call leaves `matches` false, as today.

## Affected areas

- `crates/lohuwika-core/src/sim/linear_solver.rs`: backend choice, fallback.
- New file(s) in `crates/lohuwika-core/src/sim/` for the sparse LU.
- `crates/lohuwika-core/src/sim/circuit/mod.rs`: stats fields (R6).
- `docs/`: `N_MIN` and backend description.
- `crates/lohuwika-core/tests/golden.rs`: `Dense` pinned (TC-006-1), new test
  of R4b (may also be its own test file).
- `docs/TEST_CHANGES.md` and `tickets/BOARD.md`: row `TC-006-1`.

## Out of scope

- `SparsePlan` and `BatchedPlan`: unchanged.
- Golden data, golden limits, test files of other tickets. In `golden.rs`
  only the backend pin of R4 and the new test of R4b.
- Multithreading (LoHuWiKa#008), fewer copies (LoHuWiKa#007).
- C++ generator in `engine-golden/gen/`.

## Decisions and assumptions

- 2026-12-02: own sparse LU, not `SparsePlan` as default and no external
  library. Henry's choice.
- 2026-12-02: ready at once, exception from `Needs: LoHuWiKa#002` like 005.
  Henry's choice. Merge only when the golden test is green for Base on the
  build system, see 001.
- 2026-12-02: the gain depends on the input (size, density). Fixed speed
  limits only for two reference cases, else "not slower" through `N_MIN` and
  `D_MAX` (Henry's remark).
- 2026-12-02: limits of R5 near `SparsePlan` as default (measured on `dev`:
  0.38 and 0.56). Own sparse LU must be at least about as good. Henry's
  choice.
- 2026-12-02: golden pinned to `Dense`, own test sparse against dense. Henry's
  choice. Reason, measured with `SparsePlan` as default (Windows, MSYS2):
  golden 0/73, because `backend` is compared exactly; without the name all
  step and iteration counts equal; waveforms 66/73 within 1e-9, all 73 within
  "rel 1e-6 or abs 1e-12" (largest absolute error 4.9e-8 V, largest relative
  errors on values near 1e-11).
- 2026-12-02: the 1e-12 limit of R3 (assumed). Dense
  LU is `O(n^3)`, an MNA ladder is close to `O(n)`, so R5 should be easy to
  reach.
- 2026-12-02: instructions instead of time as measure, because two builds of
  the same code differed by up to 9 percentage points in time (assumed).

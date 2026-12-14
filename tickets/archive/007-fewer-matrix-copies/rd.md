# 007 - Fewer matrix copies and allocations per step

- Status: done
- Difficulty: medium (several files in solver and transient loop, result bits must stay equal)
- Task: none
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/007-fewer-matrix-copies
- Merge into: dev
- Needs: none
- Related: LoHuWiKa#006 (same file `linear_solver.rs`, merge early)
- Decision: [2026-12-08-007](../../../decisions/closed/2026-12-08-007-negative-checks-c7-c9.md)
- Version impact: Z

## Goal

Profile of `dev` `86a1476` (callgrind, Linux, 2026-12-02): `memcpy` takes
27.1 % of all instructions in `bench_rc_ladder_100` and 18.5 % in
`bench_mos_bank_32`. Half comes from `LinearSolver::dense_factor`
(`self.lu.extend_from_slice(matrix)`), half from `Engine::step`. Further
copies: `self.original.extend_from_slice(matrix)`, `b.to_vec()` and
`b.clone()` in `solve`, `state.clone()`. `malloc`/`free` take 2.8-8.0 %. Same
results, less copying.

## Requirements

- R1: Results stay bit-identical: checksum (last field of the output line) of
  all 5 cases of `bench_circuits` equal to Base; golden test and CLI golden
  test pass as on Base.
- R2: Instructions (callgrind, setup in `eval.md`, absolute counts, not
  shares) in `__memcpy*` plus `__memmove*` at most 25 % of Base in
  `bench_rc_ladder_100` and `bench_mos_bank_32`, at most 100 % in the others.
- R3: Instructions in `malloc`, `free`, `realloc` and `_int_*` together at most
  50 % of Base in every case of `bench_circuits`.
- R4: Total instructions at most 100 % of Base in every case of
  `bench_circuits`.
- R5: Public API of `lohuwika-core` unchanged: no existing `pub` item removed or
  changed in its signature. Existing test files unchanged.

## Edge cases and errors

- Plan backend fails during `solve`: fallback to dense LU still works and
  gives the same bits as on Base (the matrix kept today in `original` must
  stay available, copied or not).
- Failing factor call leaves `matches` false, as today.
- Error texts unchanged: `MNA singular or ill-conditioned matrix`,
  `MNA has NaN or infinite coefficients`, `incorrect RHS size`,
  `invalid MNA matrix dimensions`.

## Affected areas

- `crates/lohuwika-core/src/sim/linear_solver.rs`: buffer reuse, no extra copies.
- `crates/lohuwika-core/src/sim/circuit/transient.rs`: matrix and state copies
  per step, allocations per step.

## Out of scope

- New solver or new numerics (LoHuWiKa#006), threads (LoHuWiKa#008).
- Order of floating point operations: unchanged, else R1 fails.
- Golden data, test files, C++ generator.

## Decisions and assumptions

- 2026-12-02: ready at once, exception from `Needs: LoHuWiKa#002` like 005.
  Henry's choice.
- 2026-12-02: limits as absolute counts against Base, not as shares. A
  faster solver (LoHuWiKa#006) makes the total smaller, so a share limit would
  get harder without any change here (Henry's remark).
- 2026-12-02: limits of R2 to R4 (assumed), from the profile above.
- 2026-12-02: public API stays as it is, internal variants may be added
  (assumed).
- 2026-12-08: Henry, decision 2026-12-08-007 option A: C7 and C9 compare the
  worse copy with the branch, not with Base. R3 and R4 unchanged.

# 162 - Progress

- Base commit: `7ae4f29` (`dev` with the lock).
- 2026-12-17: reference branch (`bd9c713`) merged, commit `4fe8370`. Conflicts and how
  they were resolved: see its commit message. Changes of `transient.rs` since `ee0ae70`
  checked against `compiled/run.rs`:
  - 151 warnings: the coarse fixed step is not compiled (`fixed step` is unsupported); the
    warning without an operating point is set by `compiled/run.rs` (`NO_OPERATING_POINT`).
    New: `compiled::run` and `table::run` pass the warning on, also after a failed run.
  - 106 load drivers: drivers are unsupported (`pin drivers`), so the general solver runs.
  - 161: in the reference already.
- Full test run after the merge: 1587 passed, 0 failed, 14 ignored.
- Test changes: TC-162-1 (tests of `stream_rows` removed with it).
- 2026-12-17: R8 independent review of every `unsafe` block:
  [report](../../../docs/reviews/2026-12-17-162-unsafe.md). No reachable bug; P1 to P4 fixed
  in `9292098`. Clippy Rust 1.100 Linux and Windows clean.
- 2026-12-17: R3 on suite50 (Linux): 50 of 50 byte-identical for default, `LOHUWIKA_CODE=table`,
  `LOHUWIKA_SIMD=base`, `--threads 1`, `--threads 4`; all 50 compiled (`fallback` null).
- 2026-12-17: R7: `prctl(PR_SET_MDWE, PR_MDWE_REFUSE_EXEC_GAIN)` (Linux refuses executable
  memory): `solver` "table", exit 0, no message, CSV identical to machine code.
- 2026-12-17: R6: `run --fixed-step` gave no reason (`compiled` only set for adaptive steps).
  Fixed in `6d07e59`. Then 25 short netlists x (fixed step, gear, euler): 75 of 75 identical
  to base `7ae4f29` (CSV, stderr without the timing line, exit); reasons "fixed step",
  "integration method"; the 24 runs that fail do so on both. Repository netlists: 105 compiled,
  1 fallback ("breakpoints"), identical to base.
- 2026-12-17: R5 (Linux, 5 runs, median): against `ee0ae70` long 9.07 (geometric mean,
  minimum 5.00), short 4.71; against `dev` `7ae4f29` long 3.14, short 2.02, no netlist
  slower (minimum 1.23).
- 2026-12-17: R4, 48 netlists (without `smps_l1`, `smps_l2`), `accuracy --same-times` with the
  old engine of `--check-old-engine` on the time points of the new run: worst ratio 1.0046.
- 2026-12-17: C1/C2 in `ubuntu:24.04` without any compiler: 50 of 50 machine code, no fallback.
  C5 (operands of one subtraction swapped) and C7 (one signal times 1.001) detected. C9: new
  test `compiled_fallback.rs`. C10: empty circuit, singular matrix: same text; step limit:
  same code and exit, the time in the text differs (other steps).

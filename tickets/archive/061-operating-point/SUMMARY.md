# 061 - Summary

- Result: done. `.op` without `.tran` prints `name,value,unit` (R1);
  `--op-out <file>` with `.tran` (R2); notice when the aid was needed (R3);
  values bit-identical to the transient start (R4). E1040 for no
  convergence. Rust: `Circuit::operating_point`, `OperatingPoint`,
  `OpOutcome`. The transient start code moved into `find_operating_point`
  (shared, same arithmetic). Doc `docs/api/operating-point.md`.
- Merged into: `dev`
- Version impact: Y
- Base commit: `6e68fea`. Last complete progress: `PROGRESS.md` on the
  ticket branch (`7edc9ef`), replaced by this summary.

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

## Rejected approaches

- gmin or source stepping as in the ticket text: the engine has neither; the
  transient start uses only the continuation. Adding new aids would change
  the transient start (R4) and the golden data.
- OP from a plain Newton solve with the continuation as fallback: values
  would differ from the transient start beyond 1e-9 (Newton tolerance).

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | 935 passed, 0 failed, 4 ignored (base 915; 20 new: 7 core, 12 CLI, 1 doc test); golden cases unchanged |
| `cargo fmt --all --check` | pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker) | pass (after `lohuwika_math::atan` in the test) |

Checks: C1 `c1_divider`, C2 `c2_diode_matches_the_transient_start`, C3/C8
`c3_c8_op_out_writes_the_file_and_keeps_the_transient`, C4
`c4_operating_point_equals_the_transient_start`, C5 `c5_aid_is_reported`, C6
`c6_parallel_voltage_sources_keep_the_engine_error`, C7
`c7_no_convergence_is_e1040`, C9 in `c1_divider`, C10
`c10_changed_value_fails_the_compare`. Not verified locally: Windows (CI).

## Test changes

- TC-061-1: `c7_too_long_run_fails_with_folder_and_time` (059) used one RC
  stage as slow netlist; on the Linux CI runner it hit the engine step limit
  (3e6) in under 1 s, dev CI red on `6e68fea`. Now a 40-stage RC ladder
  (12 s locally); expectation and limit unchanged. Proof: with a 20 s limit
  the test fails. See `docs/TEST_CHANGES.md`.

New files `lohuwika-core/tests/operating_point.rs`,
`lohuwika-cli/tests/op.rs`.

## Follow-up after merge

- Windows CI on dev `9fb5a15`: `unwritable_op_out_is_an_error` failed with
  "write netlist: path not found". Cause: all `Scratch` of one test process
  shared one folder; a parallel test's `Drop` removed it when empty. Fix:
  one folder per `Scratch` (`tests/support/mod.rs`); no expectation changed.

## Open points

- 2026-12-11: Henry confirmed by mail the notice text
  (`pseudo-transient continuation`) and the other assumptions above, with
  one change: E1040 reports the largest scaled Newton update, not the KCL
  residual; the text says `largest update` (ticket 095).
- Deviation from eval.md C5: C5 asks for `notice: op converged with gmin
  stepping`; the engine has no gmin stepping, so the notice names the aid it
  uses: `notice: op converged with pseudo-transient continuation`. Henry
  confirmed this on 2026-12-11.
- C7 (`examples.rs`, TC-061-1) still depends on machine speed; a check that
  does not depend on run time is welcome in a later ticket (Henry,
  2026-12-11).
- `.nodeset`: later (out of scope).

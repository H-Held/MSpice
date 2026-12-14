# 048 - Summary

- Result: done. Review of 001, 002, 004, 006, 007: 38 findings (F1 to F38).
  23 fixed (dead code, stale comments, duplication in `transient.rs`, LU code,
  `lohuwika-spice`, CLI usage text; 3 new tests for untested paths), 3 bugs as
  new tickets 050, 051, 052, the rest kept with reason. No behaviour change:
  golden error 0, `bench_circuits` checksums equal to base, same error texts.
- Merged into: `dev`
- Version impact: none
- Last complete progress: `PROGRESS.md` on the ticket branch (`1b9c7c9`),
  replaced by this summary.

## Scope

Code of 001, 002, 004, 006, 007 and code they touch. 001 is the whole Rust
port (about 27000 lines in `crates/*/src`): reviewed by area, with focus on
the code changed by 006 and 007 (`linear_solver.rs`, `sparse_lu.rs`,
`transient.rs`). 002: CI and docs. 004: `docs/protocol/` only.
Locked tickets at start: none besides 048, so no file is skipped (R5).

## Findings

Review: own reading plus three read-only review passes (solver, transient,
SPICE/CLI/library crates); every finding checked against the code before use.

| # | File | Kind | Finding | Result |
|---|---|---|---|---|
| F1 | `tickets/029-stepwise-engine/eval.md` | other (stale link) | link to `007-fewer-matrix-copies/eval.md` broken since 007 was archived | fixed (`../archive/...`) |
| F2 | `lohuwika-core/src/sim/circuit/transient.rs` | dead code | `_term_is_copy` with `#[allow(dead_code)]`, no caller, checks nothing (`Term` derives `Copy`) | fixed (removed) |
| F3 | same | stale comment | doc of `newton_max_default` described a behavioural source | fixed |
| F4 | same | stale comment | BJT terminal order said `{collector, emitter, base}`, code uses `[a, c, b]` = collector, base, emitter | fixed |
| F5 | same | stale comment | `REUSED_ACCEPT` called "operating-point acceptance"; it is the simplified-Newton (`reuse_jacobian`) acceptance | fixed |
| F6 | same | unclear structure | local alias `max_lu_reuses` of `MAX_LU_REUSES`, used once | fixed (constant used) |
| F7 | same | duplication | exact-or-difference partial derivative written twice (`nlcurrent`, `Bv` stamp) | fixed (`partial`, same expression order) |
| F8 | same | duplication | `fn_` / zero-fallback selection written twice (`Bi`, `Bv`) | fixed (`behaviour`) |
| F9 | same | duplication | breakdown limiting repeats the `limit` closure with a shift | kept: a `shift` parameter touches the hot Newton limiting for little gain |
| F10 | same | duplication | Newton-failure handling (message, `h = dt / newton_cut`) in predictor and step-doubling branches | kept: control flow with `continue` in both callers; a helper is not clearer |
| F11 | `lohuwika-core/src/sim/circuit/mod.rs` | unclear structure | `x.is_nan() \|\| x <= 0.0 \|\| !x.is_finite()`, `is_nan` redundant | kept: same truth table, readable, validation code |
| F12 | `lohuwika-core/src/sim/circuit/device.rs` | stale comment | field table of `D` missed `t` (BV), `u` (IBV), `q` (NBV) set by `diode_model` | fixed |
| F13 | `lohuwika-core/src/sim/circuit/settings.rs`, `transient.rs` | missing test | `reuse_jacobian` (path reworked by 007) not tested | fixed: `reuse_jacobian_keeps_the_waveform` (`tests/sim.rs`) |
| F14 | same | missing test, stale comment | `lte_chgtol` / `lte_chgtol_cmax` not tested; doc did not say it works only with `LteMethod::Predictor` | fixed: `lte_chgtol_floor_applies_to_small_capacitance_nodes_only`, doc line |
| F15 | `lohuwika-core/src/sim/circuit/mod.rs` | bug | `nmos` accepts non-finite `k`, `vth`, `lambda` (`pmos` rejects them); same gap for plain `diode` and LED `k`, `s`, `p` | new ticket 050 |
| F16 | `lohuwika-core/src/sim/circuit/transient.rs` | bug (latent) | `record` pushes no current for a probed `Bi` without `fn_`, `currents` counts it; unreachable today | new ticket 051 |
| F17 | `lohuwika-core/src/sim/linear_solver.rs` | stale comment | module and struct doc missed `SparseLu`; `stamped` "only used by Plan" (also `Auto`, `SparseLu`) | fixed |
| F18 | `linear_solver.rs`, `sparse_lu.rs` | duplication | pivot floor `1e-20` three times; singular message built twice | fixed (`PIVOT_MIN`, shared `singular()`) |
| F19 | `linear_solver.rs` | duplication | capture/commit and restore/factor sequences repeat in `factor_impl` and the plan fallback | kept: order of `capture_original`, `restore_lu`, `has_original` matters on failure; risk higher than gain |
| F20 | `linear_solver.rs` | unclear structure | `if self.sparse.active { if let Some(lu) ...` looks like it can fall through | fixed (comment on the invariant) |
| F21 | `linear_solver.rs`, `sparse_plan.rs` | duplication | `max_f` twice | kept: `sparse_plan.rs` (C++ port of the plan) not touched for one helper |
| F22 | `sparse_lu.rs` | dead code | `SparseLu::size`, `factor_nnz`, `ready` unused | kept: public API |
| F23 | `lohuwika-core/tests/sparse_lu.rs` | stale comment, unclear structure | the two `allow` comments were swapped; `const N` between `use` lines | fixed |
| F24 | same | missing test | `SparseLu` direct paths (refactor before analysis, `bad pivot` text, `solve` without factors, flags after failure) | fixed: `sparse_lu_states_and_errors_directly` |
| F25 | `linear_solver.rs` tests, `tests/linear_solver.rs`, `tests/sparse_lu.rs` | duplicate test | NaN message checked three times | kept: removing a test needs a TC entry; each runs another entry point |
| F26 | `sparse_lu.rs` | bug | `refactor` takes `amax` with `f64::max` (skips NaN): a NaN below the pivot is not `bad pivot`; `analyze` rejects it | new ticket 052 |
| F27 | `lohuwika-spice/src/expr/format.rs`, `lohuwika-cli/src/csv.rs`, `lohuwika-libformat/src/util.rs` | duplication | `strip_zeros` three times | fixed in spice (returns `&str` like the others); cross-crate kept (would need public API) |
| F28 | `lohuwika-spice/src/expr/parse.rs`, `lexer.rs` | duplication | `trim_c`, `lower` copies of `lexer::trim`, `lexer::lower` | fixed (lexer versions used) |
| F29 | `lohuwika-spice`, `lohuwika-libformat`, `lohuwika-core` tests | other (redundant clone) | clippy `redundant_clone`: `parse.rs`, `manifest.rs`, `model.rs`, `tests/solver_fix.rs` | fixed; `checker.rs:906` kept: clippy false positive (`rel` used later, does not compile without clone) |
| F30 | `lohuwika-spice/src/import/sources.rs`, `lohuwika-libformat/src/library/manifest.rs` | other | private methods that do not use `self` | kept: grouped with callers |
| F31 | `lohuwika-cli/src/lib.rs` | duplication | no-argument and `--help` arms print the same text | fixed (`usage`) |
| F32 | `lohuwika-libcheck/build.rs`, `tests/ctest.rs`, `tests/fixtures.rs` | stale comment | point to removed CMake files | fixed (rules described, "former CMake") |
| F33 | `lohuwika-spice/src/expr/mod.rs` | stale comment | "see the C++ reference `engine/...hpp`", file gone | fixed |
| F34 | `lohuwika-libcheck/tests/common.rs` | stale comment | doc of `check_expected` said `check <target>`, takes any args | fixed |
| F35 | `lohuwika-libcheck/tests/ctest.rs` | duplicate test | 7 tests repeat stronger tests in `tests/cli.rs` | kept: file is a 1:1 mirror of the former CTest list; removal is Henry's call (question in SUMMARY) |
| F36 | `lohuwika-spice/tests/spice_robust.rs`, `spice_netlist_errors.rs` | duplication | `fixtures_dir()` twice | kept: small, would need `allow(dead_code)` in support |
| F37 | `lohuwika-cli/tests/differential.rs`, `lohuwika-libcheck/tests/differential.rs` | other | ignored tests need a C++ binary that is gone | kept, question to Henry in SUMMARY |
| F38 | `docs/protocol/` (004) | none | links and text checked | no finding |

## Eval checks

| # | Result |
|---|---|
| C1 | pass: findings table above, every row with file, kind, result |
| C2 | pass: every changed file has a finding (F1 to F34); `tickets/` changes are ticket admin |
| C3 | pass: see Tests |
| C4 | pass: all negative tests of the 5 tickets unchanged and green; error texts unchanged (shared `singular()` gives the same text) |
| C5 | pass: no behaviour change (golden error 0, checksums equal); bugs F15, F16, F26 link tickets 050, 051, 052 |
| C6 | pass: no test merged or removed, no `Test-Change` needed; 3 tests added |
| C7 | pass: no expected value, tolerance, skip or golden file changed (`tests/solver_fix.rs`: only a redundant `.clone()` in a struct update) |
| C8 | pass: no ticket locked besides 048 |

## Tests

| Command | Result |
|---|---|
| `cargo test --release --locked --workspace --no-fail-fast` (Linux) | 669 passed, 0 failed, 4 ignored (3 new tests) |
| `cargo test --release --locked -p lohuwika-core --test golden` | 73/73, max relative error 0 |
| `bench_circuits` 5 cases, base `618e115` and branch | checksums identical (`efdb8e705b16caf4`, `f3bedd35684fe01e`, `128d0d6bb9d277f9`, `e2cbd93d2e12a28e`, `e2b07d02ed7f317b`) |
| `cargo fmt --all --check`, clippy workspace `-D warnings` | pass |
| Negative: `reuse_jacobian` path off, `lte_floor` 0 (temporary) | both new tests fail (`reused-LU path not taken`, `43 accepted, plain 43`) |
| Negative: `SparseLu::solve` without `ready` guard (temporary) | new test fails (index out of bounds) |

CI run 48169270032 (`1b9c7c9`): all jobs success (ubuntu-latest,
windows-latest, cargo deny).

## Test changes

- None (no expectation changed, no test merged or removed).

## Questions for Henry

- F35: `lohuwika-libcheck/tests/ctest.rs` mirrors the former C++ CTest list; 7
  of its tests repeat stronger tests in `tests/cli.rs`. Keep the mirror, or
  remove them (test change TC) in the next cleanup?
- F37: the ignored differential tests need the C++ binaries of `759ab38`.
  Keep as archive, or remove?

## Skipped files for the next cleanup

- None (no other locks).

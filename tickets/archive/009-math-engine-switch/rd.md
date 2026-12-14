# 009 - Engine uses own maths library, new golden data from C++ with the same maths

- Status: done
- Difficulty: expert (golden data, C++ build of an old commit, bit equality on Windows and Linux)
- Task: none
- Requested by: Henry
- Locked by: none
- Base: ticket/005-math-library
- Branch: ticket/009-math-engine-switch
- Merge into: ticket/005-math-library
- Needs: LoHuWiKa#005: crate `lohuwika-math` on `ticket/005-math-library` meets R1 to R7 of 005 (its eval C1 to C14 pass)
- Related: LoHuWiKa#001 (golden test red on Linux), LoHuWiKa#006, LoHuWiKa#007 (same engine files)
- Decision: [2026-12-01-001](../../decisions/closed/2026-12-01-001-golden-linux.md) (option C, new golden data released); Henry, 2026-12-03 (this ticket)
- Version impact: Y

## Goal

Option C of the golden decision, second half. `lohuwika-core` and `lohuwika-spice`
call `lohuwika-math` instead of `std` maths. Then Windows and Linux give the same
bits, and the golden test gets green on Linux. New golden data come from the C++
engine (`759ab38`) with the same maths functions, never from Rust. After this
ticket, 005 and 009 go to `dev` together (005 does not merge alone).

## Requirements

- R1: Every call of `exp`, `ln`, `ln_1p`, `powf`, `sin`, `cos`, `atan`, `tanh`,
  `sinh`, `cosh`, `cbrt` on `f64` in `crates/lohuwika-core` and
  `crates/lohuwika-spice` goes to `lohuwika-math`. Also the `Scalar` impl for `f64`
  in `crates/lohuwika-core/src/dual.rs`. Inventory on `dev` (2026-12-03, grep):
  `exp` 27, `powf` 17, `ln` 17, `sin` 12, `powi` 11, `cos` 8, `tanh` 5, `sinh`
  5, `ln_1p` 5, `cosh` 5, `atan` 5, `cbrt` 2, `sqrt` 16 (includes calls on
  `DoubleDouble` and other `Scalar` types).
- R2: `sqrt` stays `std`: IEEE 754 requires correct rounding, so bits are the
  same everywhere. `powi`: prove bit equality on Windows GNU and Linux (hash over
  at least 200000 results, like 005 R3), or move it to `lohuwika-math` with a
  fixed multiplication order. Record which in `SUMMARY.md`.
- R3: Lint against direct `std` maths. `clippy.toml` gets `disallowed-methods`
  for `f64::exp`, `f64::ln`, `f64::ln_1p`, `f64::powf`, `f64::sin`, `f64::cos`,
  `f64::atan`, `f64::tanh`, `f64::sinh`, `f64::cosh`, `f64::cbrt` (plus
  `f64::powi` if R2 moves it). Reason text: `use lohuwika-math, see LoHuWiKa#009`.
  `lohuwika-math` itself and its tests may allow it locally with
  `#[allow(clippy::disallowed_methods)]` and a comment. The CI already runs
  clippy with `-D warnings`, so `.github/` needs no change.
- R4: New golden data. The generator `engine-golden/gen/` is built against the
  C++ engine of commit `759ab38` with the same maths functions as R1. Way: link
  `lohuwika-math` as a C ABI static library and route the C++ maths calls
  (`std::exp`, `std::log`, `std::log1p`, `std::pow`, `std::sin`, `std::cos`,
  `std::atan`, `std::tanh`, `std::sinh`, `std::cosh`, `std::cbrt`) to it,
  without changing the engine sources of `759ab38` (header or link-time
  override in `gen/` only) (assumed way; another way is fine if it meets R5).
  Same for the CLI golden files in `engine-golden/cli/`.
- R5: Proof that C++ really uses the same functions: the generator writes, before
  the cases, a check file with the results of all 11 functions at 1000 fixed
  inputs; it equals the same list made by `lohuwika-math` bit for bit.
- R6: Generated on Windows (MSYS2 UCRT64) **and** on Linux (Debian 12): both
  outputs identical, byte for byte. Only then commit them. Commands and tool
  versions in `engine-golden/README.md`.
- R7: Golden test of the Rust engine with the new data: all 73 cases pass on
  Windows GNU (MSYS2 linker) and Linux, with the unchanged limit (relative error
  1e-9). The CLI golden test too.
- R8: No change of tolerances, limits or comparison code in
  `crates/lohuwika-core/tests/golden.rs` and the CLI golden test.
- R9: Speed: `bench_circuits` (5 cases), instructions (callgrind, Linux),
  median of 5 runs: at most 1.02 times Base for every case (maths is at most
  5.4 % of the instructions; 005 allows 1.70 per function since 2026-12-08,
  most functions are faster than `std`; this limit is the hard guard)
  (assumed limit).
- R10: Remove the Linux expected-deviation list of LoHuWiKa#044 from
  `crates/lohuwika-core/tests/golden.rs`. R8 does not block this removal. All
  73 cases then pass on Linux with 1e-9 (R7).

## Edge cases and errors

- C++ generator with only some functions routed (for example `pow` missing):
  the check file of R5 differs; generation stops with exit 1 and prints
  `maths mismatch: <function> <input> <cpp bits> <rust bits>`. No case file is
  written.
- Windows and Linux outputs differ (R6): do not commit. Stop and open a decision
  with the first differing case and sample.
- A golden case still fails after the switch (R7): do not loosen anything. Open
  a decision with the measured values.
- `lohuwika-math` returns NaN where `std` returned a number for a valid circuit:
  this is a bug in 005. Fix it on `ticket/005-math-library` first, with a test
  there.

## Affected areas

- `crates/lohuwika-core/`, `crates/lohuwika-spice/`: calls, `Cargo.toml` dependency
  on `lohuwika-math` (path dependency inside the workspace).
- `crates/lohuwika-core/src/dual.rs`: `Scalar` for `f64`.
- `clippy.toml`: `disallowed-methods`.
- `crates/lohuwika-math/`: C ABI feature or wrapper crate for R4, `powi` if R2
  moves it.
- `engine-golden/gen/`: maths routing, check file of R5. `engine-golden/cases/`,
  `engine-golden/cli/`: new data. `engine-golden/README.md`: commands, versions.
- `Cargo.lock`, `CHANGELOG.md`, `docs/TESTING.md` (Linux no longer has 4 failing
  cases), `decisions/closed/2026-12-01-001-golden-linux.md` is history: do not
  edit it.
- `AGENTS.md` (protected): crate table row for `lohuwika-math` and the sentence on
  the 4 Linux cases. Change only with Henry's order. This ticket does not give
  it; list the needed text in `SUMMARY.md`.

## Out of scope

- Golden limits and comparison code (R8). Tolerances of other tests.
- `DoubleDouble` and `LongDouble` in `ext.rs`: own algorithms, no `std` maths.
- `.github/`, `deny.toml`.
- Other platforms (macOS, ARM, MSVC).

## Decisions and assumptions

- 2026-12-03: Henry ordered this ticket. `Base` and `Merge into` are
  `ticket/005-math-library` (option C: 005 and the engine switch merge to `dev`
  together). The merge of `ticket/005-math-library` into `dev` after this
  ticket follows the normal merge rules; the lock holder of 009 may do it with
  the 005 lock released.
- 2026-12-02: new golden data released by Henry, source C++ `759ab38` with the
  same maths functions, never Rust
  ([decision](../../decisions/closed/2026-12-01-001-golden-linux.md#answer)).
- 2026-12-03: lint via clippy `disallowed-methods` instead of a new CI step, so
  `.github/` stays unchanged (assumed).
- 2026-12-03: way of R4 (C ABI static library, override in `gen/` only) and the
  speed limit of R9 (assumed).

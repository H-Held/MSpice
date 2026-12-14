# 009 - Summary

- Result: done. The Rust engine and SPICE expressions compute `exp`, `ln`,
  `ln_1p`, `powf`, `powi`, `sin`, `cos`, `atan`, `tanh`, `sinh`, `cosh`,
  `cbrt` with `lohuwika-math`; `clippy.toml` forbids the `std` functions. New
  golden data from the C++ engine `759ab38` with the same maths (link-time
  routing in `engine-golden/gen/`), byte-identical on Debian 12, Arch, MinGW
  under Wine and MSYS2 UCRT64 (Henry). Golden test 73/73 at 1e-9 on Linux and
  Windows; Linux list of LoHuWiKa#044 removed.
- Merged into: `ticket/005-math-library` (goes to `dev` with 005)
- Version impact: Y
- Last complete progress: `PROGRESS.md` on the ticket branch (`916cc99`),
  replaced by this summary.

## Design

- R1/R3: calls rewritten to `lohuwika_math::<fn>(x)`; `clippy.toml`
  `disallowed-methods` for the 11 functions plus `powi`. Tests and test
  modules that need `std` for reference values allow it locally with a
  comment.
- R2: `powi` moved to `lohuwika-math` (binary powering, `1/product` for
  `n < 0`). Reason: `f64::powi` on Windows GNU (libgcc `__powidf2`) gave hash
  `0x69d17dc2117d31e2` under Wine, Linux `0xfae5b658876e013a`.
  `tests/powi_bits.rs`: hashes over 200000 results, powers of two exact for
  `|n| <= 1023`.
- R4: `engine-golden/gen/mathlib` (own workspace, `staticlib`, C ABI
  `lohuwika_math_<name>`); `gen/math_override.cpp` defines `exp`, `log`,
  `log1p`, `pow`, `sin`, `cos`, `atan`, `tanh`, `sinh`, `cosh`, `cbrt`
  (link-time override of libm/UCRT); `-fno-builtin-<name>` in
  `gen/CMakeLists.txt`. Also linked into the C++ `lohuwika` for the CLI
  goldens. Engine sources of `759ab38` unchanged.
- R5: `golden_gen` first runs a routing probe (overrides return a marker
  value while `lohuwika_math_route_probe` is set), then 1000 inputs per
  function (splitmix64, mix of engine range, small, raw bits, tiny) against
  `lohuwika_math_<name>`; writes `engine-golden/maths_check.csv`.
  `crates/lohuwika-math/tests/maths_check.rs` recomputes all 11000 lines.
  Probe needed: glibc uses the same ARM routines for `exp`, `log`, `pow`;
  they differ from `lohuwika-math` in only 0.6, 0.005, 0.7 of 1000 random
  inputs, so the bit list alone does not show a missing routing on Linux.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-08 | `powi` into `lohuwika-math` (R2 second way) | `f64::powi` on Windows GNU (libgcc `__powidf2`) gave other bits (hash `0x69d17dc2117d31e2` vs `0xfae5b658876e013a`) |
| 2026-12-08 | Routing probe in `golden_gen` in addition to the R5 check file | glibc and the Wine CRT use the same ARM routines for `exp`, `log`, `pow` as `lohuwika-math`; the bit list alone did not show a missing routing (C7) |
| 2026-12-08 | Golden data committed on the branch before the Windows run; merge waited for R6 | Henry needed the files to compare |
| 2026-12-08 | CLI goldens unchanged; `cli/basic.stderr` keeps the Windows path separator | routed C++ `lohuwika` gives the same files; TC-001-1 |
| 2026-12-08 | Henry (R6): `dbghelp synchronization` added to the Windows link libraries of `gen/` | MSYS2 link failed on `WaitOnAddress` / `WakeByAddress*` from Rust `std`; Wine did not show it |
| 2026-12-08 | C11 read as a whole (engine with all `std` maths) | one function back to `std` stays below 1e-9 on Linux |
| 2026-12-08 | C15 with 10^4 instead of 10^6 calls per step | 10^6 runs for hours under callgrind; 10^4 already gives 1.8 to 34 times |

## Eval checks

| # | Result |
|---|---|
| C1 | pass (local clippy 1.97 with `-A clippy::needless_range_loop -A clippy::manual_range_contains`, old dev findings; CI 1.100) |
| C2 | pass: `error: use of a disallowed method f64::exp`, note `use lohuwika-math, see LoHuWiKa#009`, exit 101 |
| C3 | pass: hits only in comments, `DoubleDouble`/`LongDouble` methods, and test modules with `#![allow(clippy::disallowed_methods)] // LoHuWiKa#009 R3: ...` |
| C4 | pass: `powi_bits` on Linux and in CI Windows (run 48083947624, `085f2ef`) |
| C5 | pass: `powi` result for `n = -3` times `1 + eps`: `2^-3` and hash assertion fail |
| C6 | Linux pass (Debian 12 and Arch): exit 0, check file equal to `lohuwika-math` (Rust test 3 passed); Windows: MinGW under Wine pass; real MSYS2 UCRT64 (Henry): exit 0, `written 73 cases, 0 with exception`, no `maths mismatch` |
| C7 | pass: `pow` override removed: exit 1, `maths mismatch: pow 0.5 3fe6a09e667f3bcd cff10f210fb7cb3c (not routed)`, no case file; same for each of the 11 functions |
| C8 | Debian 12 = Arch = Wine: `cases/`, `maths_check.csv`, `cli/` identical (except `cli/basic.stderr` path separator, TC-001-1, Windows text kept); real Windows, MSYS2 UCRT64 (Henry, `57de692` plus link fix): `git status --short engine-golden` empty for `cases/`, `maths_check.csv`, `cli/` (146 + 1 + CLI files rewritten) |
| C9 | pass: Linux output, `sim_rc_fixed.csv` line 6 one value +1 ulp: `git diff --no-index` names the file and `@@ -6 +6 @@` |
| C10 | pass: Linux golden 73/73, max relative error 0, CLI golden pass; CI run 48083947624 (`085f2ef`) green on Windows and Linux (golden, CLI golden, `maths_check`). Before the new data (run 48079526987, `9c0fd82`) Windows failed the same 4 cases as Linux did: the Rust engine gave the Linux values on Windows |
| C11 | pass as whole: Rust engine with `std` maths (`a4c05ef`) against new data: 71/73, `solver_bjt_no_charge_params` and `solver_bjt_params_inverter` rel 4.73e-9. Single functions (`exp`, `sin`, `tanh`, `ln_1p`) back to `std` stay below 1e-9 on Linux (glibc `exp` is the same routine; 1 ulp does not grow over 1e-9); under Wine `exp` also equal (Wine CRT = musl) |
| C12 | pass: `golden.rs` equal to the state before LoHuWiKa#044 apart from the TC-009-1 `formula_ma` and the TC-009-2 comment; limit 1e-9 |
| C13 | pass: limit set to 1e-6 in a copy: `git diff a4c05ef` shows `+ if e.is_nan() \|\| e > 1e-6 {` |
| C14 | pass: callgrind, Base `dev` `49e17f5`, branch `5fb4ad7`, Docker `rust:1.100-slim-bookworm`: rc_ladder_10 0.989, rc_ladder_100 0.993, diode_chain_20 0.981, mos_bank_4 0.994, mos_bank_32 0.996; output checksums equal. Callgrind counts are deterministic, so one run each (median = value) |
| C15 | pass: copy with 10^4 `lohuwika_math::exp` per accepted step (10^6 would run for hours under callgrind): 34.1, 4.72, 5.09, 5.19, 1.83 |

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (Linux, `916cc99`) | 666 passed, 0 failed, 4 ignored |
| `cargo test --release --locked -p lohuwika-core --test golden` (Linux, `916cc99`) | `golden: 73/73 cases match, max relative error 0e0`; 3 passed |
| `cargo fmt --all --check`; clippy workspace `--all-targets -D warnings` (local 1.97 with the 2 old allows) | pass |
| CI run 48083947624 (`085f2ef`) | all jobs success: ubuntu-latest, windows-latest (golden, CLI golden, `maths_check`, `powi_bits`), cargo deny |
| `golden_gen` MinGW cross build with `916cc99` CMake, under Wine | `written 73 cases`, `cases/` and `maths_check.csv` identical |
| `golden_gen` MSYS2 UCRT64 (Henry, `916cc99`) | `written 73 cases, 0 with exception`; `git status --short engine-golden` empty |

## Test changes

- TC-009-1: `formula_ma` in `golden.rs` and the `Scalar` test in `dual.rs`
  use `lohuwika_math` (commit `9c0fd82`).
- TC-009-2: new golden data, Linux list of TC-044-1 removed (commit
  `5fb4ad7`). Comment at `all_golden_cases_match_cpp_engine`.
- Both in `docs/TEST_CHANGES.md` and the board.

## Rejected approaches

- Bit list alone as proof of routing (see Design).
- Wine as proof for Windows: Wine CRT maths is musl (`exp`, `pow` equal to
  glibc and `lohuwika-math`).

## Needed text for protected `AGENTS.md` (Henry's order needed)

- Crate table: new row
  `| \`lohuwika-math\` | own f64 maths (exp, ln, pow, sin, ...), same bits on every system |`.
- Paragraph on the golden data, replace "It was made on Windows (UCRT); 4
  cases differ on Linux, also with the C++ engine ([decision](...))." with:
  "Since LoHuWiKa#009 it is made by the C++ engine with `lohuwika-math` (same
  maths as the Rust engine); all cases pass on Windows and Linux."

## Not verified, open points

- macOS, ARM, MSVC: out of scope.
- Idea from decision 2026-12-08-044 (absolute floor per signal on steep
  edges): not needed any more, not decided.

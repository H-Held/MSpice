# 009 - Progress

Updated: 2026-12-08 (UTC evening)

## State

R1 to R5, R7 (Linux), R8, R10 done on the branch. Golden data new from the
C++ engine with `mspice-math`, byte-identical on Debian 12, Arch and MinGW
under Wine. R9 done (all cases faster than Base). R7 on Windows green in CI. R6 done
on real Windows (MSYS2 UCRT64, Henry, 2026-12-08): all files byte-identical, after
adding `dbghelp synchronization` to the Windows link libraries of `gen/`.

## Next step

Dennis: `SUMMARY.md`, merge into
`ticket/005-math-library`, 005 into `dev`.

## Design

- R1/R3: calls rewritten to `mspice_math::<fn>(x)`; `clippy.toml`
  `disallowed-methods` for the 11 functions plus `powi`. Tests and test
  modules that need `std` for reference values allow it locally with a
  comment.
- R2: `powi` moved to `mspice-math` (binary powering, `1/product` for
  `n < 0`). Reason: `f64::powi` on Windows GNU (libgcc `__powidf2`) gave hash
  `0x69d17dc2117d31e2` under Wine, Linux `0xfae5b658876e013a`.
  `tests/powi_bits.rs`: hashes over 200000 results, powers of two exact for
  `|n| <= 1023`.
- R4: `engine-golden/gen/mathlib` (own workspace, `staticlib`, C ABI
  `mspice_math_<name>`); `gen/math_override.cpp` defines `exp`, `log`,
  `log1p`, `pow`, `sin`, `cos`, `atan`, `tanh`, `sinh`, `cosh`, `cbrt`
  (link-time override of libm/UCRT); `-fno-builtin-<name>` in
  `gen/CMakeLists.txt`. Also linked into the C++ `mspice` for the CLI
  goldens. Engine sources of `759ab38` unchanged.
- R5: `golden_gen` first runs a routing probe (overrides return a marker
  value while `mspice_math_route_probe` is set), then 1000 inputs per
  function (splitmix64, mix of engine range, small, raw bits, tiny) against
  `mspice_math_<name>`; writes `engine-golden/maths_check.csv`.
  `crates/mspice-math/tests/maths_check.rs` recomputes all 11000 lines.
  Probe needed: glibc uses the same ARM routines for `exp`, `log`, `pow`;
  they differ from `mspice-math` in only 0.6, 0.005, 0.7 of 1000 random
  inputs, so the bit list alone does not show a missing routing on Linux.

## Eval checks

| # | Result |
|---|---|
| C1 | pass (local clippy 1.97 with `-A clippy::needless_range_loop -A clippy::manual_range_contains`, old dev findings; CI 1.100) |
| C2 | pass: `error: use of a disallowed method f64::exp`, note `use mspice-math, see MSpice#009`, exit 101 |
| C3 | pass: hits only in comments, `DoubleDouble`/`LongDouble` methods, and test modules with `#![allow(clippy::disallowed_methods)] // MSpice#009 R3: ...` |
| C4 | pass: `powi_bits` on Linux and in CI Windows (run 48083947624, `085f2ef`) |
| C5 | pass: `powi` result for `n = -3` times `1 + eps`: `2^-3` and hash assertion fail |
| C6 | Linux pass (Debian 12 and Arch): exit 0, check file equal to `mspice-math` (Rust test 3 passed); Windows: MinGW under Wine pass; real MSYS2 UCRT64 (Henry): exit 0, `written 73 cases, 0 with exception`, no `maths mismatch` |
| C7 | pass: `pow` override removed: exit 1, `maths mismatch: pow 0.5 3fe6a09e667f3bcd cff10f210fb7cb3c (not routed)`, no case file; same for each of the 11 functions |
| C8 | Debian 12 = Arch = Wine: `cases/`, `maths_check.csv`, `cli/` identical (except `cli/basic.stderr` path separator, TC-001-1, Windows text kept); real Windows, MSYS2 UCRT64 (Henry, `57de692` plus link fix): `git status --short engine-golden` empty for `cases/`, `maths_check.csv`, `cli/` (146 + 1 + CLI files rewritten) |
| C9 | pass: Linux output, `sim_rc_fixed.csv` line 6 one value +1 ulp: `git diff --no-index` names the file and `@@ -6 +6 @@` |
| C10 | pass: Linux golden 73/73, max relative error 0, CLI golden pass; CI run 48083947624 (`085f2ef`) green on Windows and Linux (golden, CLI golden, `maths_check`). Before the new data (run 48079526987, `9c0fd82`) Windows failed the same 4 cases as Linux did: the Rust engine gave the Linux values on Windows |
| C11 | pass as whole: Rust engine with `std` maths (`a4c05ef`) against new data: 71/73, `solver_bjt_no_charge_params` and `solver_bjt_params_inverter` rel 4.73e-9. Single functions (`exp`, `sin`, `tanh`, `ln_1p`) back to `std` stay below 1e-9 on Linux (glibc `exp` is the same routine; 1 ulp does not grow over 1e-9); under Wine `exp` also equal (Wine CRT = musl) |
| C12 | pass: `golden.rs` equal to the state before MSpice#044 apart from the TC-009-1 `formula_ma` and the TC-009-2 comment; limit 1e-9 |
| C13 | pass: limit set to 1e-6 in a copy: `git diff a4c05ef` shows `+ if e.is_nan() \|\| e > 1e-6 {` |
| C14 | pass: callgrind, Base `dev` `49e17f5`, branch `5fb4ad7`, Docker `rust:1.100-slim-bookworm`: rc_ladder_10 0.989, rc_ladder_100 0.993, diode_chain_20 0.981, mos_bank_4 0.994, mos_bank_32 0.996; output checksums equal. Callgrind counts are deterministic, so one run each (median = value) |
| C15 | pass: copy with 10^4 `mspice_math::exp` per accepted step (10^6 would run for hours under callgrind): 34.1, 4.72, 5.09, 5.19, 1.83 |

## Decisions and assumptions

- 2026-12-08: `powi` into `mspice-math` (R2 second way), see Design.
- 2026-12-08: routing probe added to R5 (see Design); the check file stays as
  R5 says.
- 2026-12-08: golden data committed on the branch after Linux and Wine runs,
  so Henry can compare his MSYS2 output with them; merge waits for his run
  (R6).
- 2026-12-08 (Henry, R6): first MSYS2 UCRT64 run failed at link time
  (`undefined reference to WaitOnAddress`, `WakeByAddressSingle`,
  `WakeByAddressAll` from Rust `std`). `cargo rustc -- --print
  native-static-libs` names `-lkernel32 -lntdll -luserenv -lws2_32 -ldbghelp
  -lsynchronization`; `dbghelp` and `synchronization` added to
  `MSPICE_MATH_NATIVE` (WIN32) in `gen/CMakeLists.txt`. Wine did not show it.
  Then all goldens byte-identical. Toolchain: `g++` 16.2.0 (Rev6, MSYS2),
  `cmake` 4.4.4, `ninja` 1.13.2, `cargo`/`rustc` 1.100.0.
- 2026-12-08: CLI goldens unchanged: the routed C++ `mspice` gives the same
  files; `basic.stderr` keeps the Windows path separator (TC-001-1).

## Rejected approaches

- Bit list alone as proof of routing (see Design).
- Wine as proof for Windows: Wine CRT maths is musl (`exp`, `pow` equal to
  glibc and `mspice-math`).

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked` (Linux) | 666 passed, 0 failed |
| `cargo test --release --locked -p mspice-core --test golden` | 73/73 cases match, max relative error 0 |
| `cargo test --release -p mspice-math --test maths_check` | 3 passed |

## Test changes

- TC-009-1: `formula_ma` and `Scalar` test use `mspice_math` (commit `9c0fd82`).
- TC-009-2: new golden data, Linux list of TC-044-1 removed.

## Open problems

- None. R6/C6/C8 closed on real Windows (see Decisions).

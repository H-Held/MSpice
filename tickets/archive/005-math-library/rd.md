# 005 - Own maths library, same bits and equally fast on Windows and Linux

- Status: done
- Difficulty: expert (numerics, bit equality on every CPU, speed limits)
- Task: none
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/005-math-library
- Merge into: dev
- Needs: none
- Related: LoHuWiKa#001 (golden data on Linux)
- Decision: [2026-12-01-001](../../decisions/closed/2026-12-01-001-golden-linux.md); R6 limits: Henry, 2026-12-03; R5/R6 1.70: [2026-12-08-005](../../decisions/closed/2026-12-08-005-speed-ln-powf.md)
- Version impact: Y

## Goal

Windows and Linux round `exp`, `ln`, `pow` etc. differently. Adaptive time steps
can amplify that. Four golden cases fail on Linux. Own library: same result bits
on both systems, highly optimised for both. Not faster on one at the cost of the
other.

This ticket builds and proves the library only. The engine uses it later, in its
own ticket: that step changes golden results and needs Henry's decision.

## Requirements

- R1: New crate `crates/lohuwika-math`. Public `f64` functions `exp`, `ln`,
  `ln_1p`, `powf`, `sin`, `cos`, `atan`, `tanh`, `sinh`, `cosh`, `cbrt`.
  Error against correctly rounded reference values (at least 300 per function):
  at most 1 ulp for `exp`, `ln`, `ln_1p`, `powf`, `sin`, `cos`; at most 2 ulp for
  the others. References come from an independent high-precision calculation,
  not from a maths library and not from LoHuWiKa code. The generator is in
  `scripts/`.
- R2: Special values as listed under "Edge cases and errors".
- R3: Same result bits on Windows and Linux, and on CPUs with and without FMA.
  Test: a hash over at least 200000 results per function, with the same expected
  value everywhere. If the code selects a path at runtime, the tests call every
  path directly.
- R4: The crate has no dependencies. Ported source code needs a licence from the
  `deny.toml` allowlist, its full licence text in the file, and an entry in
  `THIRD_PARTY.md`.
- R5: Example `math_bench` measures every function against `std`. Output per
  function: name, `std` ns, library ns, factor. It exits with 1 and prints
  `too slow: <function> <factor>` if a factor is over 1.70.
- R6: Speed, release build, default target CPU, same machine for Windows and
  Linux, median of at least 5 program runs per system:
  - every function on each system: at most 1.70 times the time of `std`
  - every function: time on the slower system at most 1.35 times the time on the
    faster system
- R7: The crate builds with Rust 1.80.
- R8: Engine and golden files stay unchanged. Golden result is the same as
  before the ticket, on Windows and Linux.

## Edge cases and errors

The functions never panic. Invalid input gives NaN, no error code.

- NaN input: NaN. Exceptions: `powf(NaN, 0) = 1`, `powf(1, NaN) = 1`.
- `ln(x)` for `x < 0` and `ln_1p(x)` for `x < -1`: NaN. `ln(+0)`, `ln(-0)` and
  `ln_1p(-1)`: minus infinity.
- `powf(x, y)` for finite `x < 0` and finite `y` that is not an integer: NaN.
- `sin` and `cos` of plus or minus infinity: NaN.
- `exp(710)`: infinity. `exp(-746)`: 0. `exp(-745)`: smallest subnormal number.
- `sin`, `atan`, `tanh`, `sinh`, `cbrt` and `ln_1p` of `-0`: `-0`. For `+0`:
  `+0`.
- A limit of R3 or R6 cannot be met: do not loosen it. Open a decision with the
  measured values.

## Affected areas

- `crates/lohuwika-math/`: new crate, tests, example.
- `Cargo.toml`, `Cargo.lock`: new workspace member.
- `scripts/`: generator of the reference values.
- `AGENTS.md` (protected): the crate table gets its new row only with Henry's
  order. This ticket does not give it.
- `THIRD_PARTY.md`, `CHANGELOG.md`.

## Out of scope

- Use of the library in `lohuwika-core` or `lohuwika-spice`, and a CI check against
  direct `std` maths: [LoHuWiKa#009](../009-math-engine-switch/rd.md).
- Golden files, golden limits, `deny.toml`, `.github/`.
- Other platforms (macOS, ARM, MSVC). Do not claim them without a test.

## Decisions and assumptions

- 2026-12-08: Henry set R5 and R6 to 1.70 for every function (decision
  2026-12-08-005). Reason: FMA-free code; on Windows (Ryzen 5 5600) `sin`
  1.567, `cos` 1.500, `ln_1p` 1.223; on Linux (i7-9850H) `powf` 1.529. Maths
  is at most 5.4 % of a run; LoHuWiKa#009 R9 (at most 1.02 for whole circuits)
  stays the hard guard. Windows checks C1 to C6 pass (2026-12-08).
- 2026-12-03: Henry set the Windows against Linux factor of R6 to 1.35, so
  measurement noise does not fail it. Test version: `exp` 1.30, `cbrt` 1.23.
  Whole circuits: at most 1.02 times Base in instructions, checked in
  [LoHuWiKa#009](../009-math-engine-switch/rd.md) R9.
- 2026-12-03: Henry set R5 and R6 to 1.15 (was 1.05 against `std`, 1.10
  Windows against Linux). Reason: profiling of 2026-12-02 shows maths is at most
  5.4 % of the instructions (`bench_diode_chain_20`). So 15 % slower maths costs
  at most about 0.8 % of a whole run. Older entries with 1.05 and 1.10 are
  history.
- 2026-12-03: engine ticket is [LoHuWiKa#009](../009-math-engine-switch/rd.md).
- 2026-12-02: Henry chose option C
  ([decision](../../decisions/closed/2026-12-01-001-golden-linux.md)). So this
  ticket does not merge alone: the engine ticket starts from
  `ticket/005-math-library` and both go to `dev` together. R8 and C15 apply to
  the commits of this ticket only. New golden data are released for the engine
  ticket; source is the C++ engine (`759ab38`) with the same maths functions.
- 2026-12-01: Henry ordered this ticket as one of the first. So it has no
  `Needs: LoHuWiKa#002`. It also prepares a fix for LoHuWiKa#001.
- 2026-12-01: engine switch is not part of this ticket, so the open decision on
  golden data does not block it (assumed).
- 2026-12-01: no circular wait (assumed). With option C, the golden test on Linux
  only gets green with the engine switch. Then the engine ticket starts from
  this branch (`Base` and `Merge into`: `ticket/005-math-library`). After that,
  both go to `dev` together. First update R8, C15 and "Out of scope" here to the
  decision. With option A or B, this ticket merges alone.
- 2026-12-01: own crate `lohuwika-math` (assumed). "Own" means no dependencies;
  ported code with an allowed licence is fine (assumed).
- 2026-12-01: limits 1 and 2 ulp, 1.05 and 1.10 (assumed). 1.05 and 1.10 are for
  single functions, not for whole circuits.
- 2026-12-01: a test version exists on Henry's PC, local branch
  `experiment/math-module` (`e8bcc7a`). It is **not** on GitHub, uses `libm`, and
  changes the engine. Do not merge it as it is. Its findings:
  - 0 of 75 circuits differ between Windows and Debian 12 on one PC; `dev`: 14
    of 75. Only one CPU tested.
  - It misses the limits of R6. Factors over 1.05: `powf` 1.14 to 1.16 on Linux,
    `sinh` 1.12 on Windows. Windows and Linux differ by more than 1.10: at least
    `exp` (3.54 and 2.72 ns) and `cbrt` (10.15 and 12.46 ns), from one program
    run. The `exp` time on Windows was 2.67 to 2.74 ns in earlier runs.
  - `exp`, `ln`, `powf`: port of ARM Optimized Routines v24.01 (MIT), without
    FMA. glibc can use FMA, which may explain its faster `powf` (not tested).
  - Crates alone are too slow for `powf`: `libm` 0.2.16 about 36 ns, `pxfm`
    0.1.30 71 to 75 ns, `std` 11 to 12 ns.
  - `sin`/`cos`: calculating both series was faster than a branch per quadrant.
  - `f64::from_bits` in constants needs Rust 1.83. Use literals.
  - Whole circuits: the result changed direction between two builds. First
    build: LED case 1.027 on Windows, 0.963 on Linux. Second build, only the
    added test code was different: 0.965 and 1.023. `inline(never)` made no
    clear difference. So do not judge the library by one circuit build.

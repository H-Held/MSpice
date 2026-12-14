# 005 - Summary

- Result: done. New crate `lohuwika-math`: `exp`, `ln`, `ln_1p`, `powf`,
  `sin`, `cos`, `atan`, `tanh`, `sinh`, `cosh`, `cbrt` (and `powi` from
  LoHuWiKa#009) with the same result bits on every system and CPU (no FMA, no
  runtime path). Speed limit 1.70 against `std` per function (decision
  2026-12-08-005). Used by the engine since LoHuWiKa#009, merged together with
  it (decision 2026-12-01-001, option C).
- Merged into: `dev` (together with 009)
- Version impact: Y
- Last complete progress: `PROGRESS.md` on the ticket branch (`cd8b1bd`),
  replaced by this summary.

## Design

- `crates/lohuwika-math`, no dependency, no unsafe, no `mul_add`, no runtime
  path. Rust does not contract `a * b + c`, so `+fma` builds give the same
  bits.
- `exp`, `ln`, `powf`: ARM Optimized Routines v24.01, non-FMA variant
  (tables printed from the compiled C data with `HAVE_FAST_FMA 0`).
- `ln_1p`, `sin`, `cos`, `atan`, `tanh`, `sinh`, `cosh`, `cbrt`: rust-lang/libm
  0.2.11 (musl/FreeBSD; `cbrt` is the musl version without FMA, newer libm
  uses a CORE-MATH port with FMA).
- Changes for speed (bits checked against references, 20000 dense samples
  each, max error 1 ulp): `tanh` `|x| > 0.55` and `sinh` `|x| >= 1` use `exp`
  instead of `expm1` (division in `expm1`); `sin`/`cos` compute both kernels
  and select the quadrant by sign bit; `rem_pio2` uses the general Cody-Waite
  step for all `|x| < 2^20 pi/2` (no branch per multiple of `pi/2`).
- Reference generator `scripts/math_reference.py`: only `+ - * /` on
  `decimal.Decimal` (120 digits, reduction of `sin`/`cos` with 420 digits),
  own series (Taylor, atanh, Machin, Newton). 400 values per function.
  Checked: `cbrt` references exactly with fractions (400 of 400), glibc
  within 1 ulp of all references (cbrt 2 ulp).

## Eval checks (Linux; Windows and WSL by Henry)

| # | Result |
|---|---|
| C1 | pass: generator twice, `git diff --exit-code` 0; 400 values per function; all limits kept (worst 1 ulp) |
| C2 | pass: temporary copy, first value of every function + 4 ulp: 11 tests fail, e.g. `exp(5e-1) = ... expected ... 4 ulp > 1` |
| C3 | pass: `tests/special.rs` (zeros by bits, infinities, `exp(710)`, `exp(-746)`, `exp(-745)`) |
| C4 | pass: same file, NaN cases and `powf(NaN, 0)`, `powf(1, NaN)` = 1 |
| C5 | pass: same hashes in release, debug, `+fma`, `target-cpu=native`, Rust 1.80, and Windows GNU cross build under wine (not real Windows). No runtime path |
| C6 | pass: `one_changed_bit_changes_the_hash` |
| C7 | pass: `cargo tree` only `lohuwika-math`; `cargo deny check licenses bans sources` ok; `cargo deny check` fails on dev already (RUSTSEC-2026-0649/0650, serde_json, not this ticket); both sources in `THIRD_PARTY.md`, full licence text in `aor/mod.rs` and `fdlibm/mod.rs` |
| C8 | pass: temporary copy with a local `GPL-3.0-only` crate: `error[rejected]`, names `gpl-only-probe`, exit 4 (a registry crate without lib target was dropped by cargo, so a path crate was used) |
| C9 | pass with limit 1.70: 5 runs exit 0 (2026-12-08 13:15, load 5 to 7). Before (1.15): exit 1, `too slow: ln`, `too slow: powf`. Windows: Henry's evidence max 1.567 (`sin`) |
| C10 | pass: `LOHUWIKA_BENCH_SLOW_EXP=2`: exit 1, `too slow: exp 2.303` (limit 1.70) |
| C11 | pass: Linux medians max 1.417 (`powf`), eval exit 0; Windows max 1.567, WSL max 1.161, slower/faster system max 1.223 (Henry's AI, same Ryzen 5 5600, decision file) |
| C12 | pass: `--scale copy:exp:1.5`: `over limit: exp: slower system 1.500 times the faster > 1.35` |
| C13 | pass: `cargo +1.80.0 build --release -p lohuwika-math` in a workspace with only this crate; tests pass with 1.80 too |
| C14 | pass: `error: core::f64::<impl f64>::from_bits is not yet stable as a const fn` |
| C15 | pass: diff empty; golden 69/73 as merge base, same 4 Linux cases, same values |
| C16 | pass: temporary copy, `solver_rl_probe` value +2e-6 relative: `solver_rl_probe: sample t=0.000002 got ..., reference ... (rel 2.04e-6)`, 5 cases differ |
| C17 | pass for `lohuwika-math` (`cargo clippy -p lohuwika-math --all-targets --locked -- -D warnings`, `cargo fmt --all --check`); workspace clippy red on dev already with local clippy 1.97 (see 007) |

## Measurements (R6, Linux)

2026-12-08 13:15, limit 1.70, 5 runs, median: exp 1.116, ln 1.269, ln_1p
0.924, powf 1.417, sin 0.921, cos 0.990, atan 0.941, tanh 0.759, sinh 0.944,
cosh 0.794, cbrt 0.442. Earlier series (10:00):

i7-9850H, load average about 11 (other programs), 5 runs, median.
`std` = glibc, which picks FMA variants at runtime on this CPU. Second column:
same runs with glibc FMA variants off
(`GLIBC_TUNABLES=glibc.cpu.hwcaps=-AVX2_Usable,-FMA_Usable,-AVX2,-FMA`).

| Function | Factor vs glibc (FMA) | Factor vs glibc without FMA | Library ns |
|---|---|---|---|
| exp | 1.130 | 0.809 | 9.9 |
| ln | 1.288 | 0.964 | 11.1 |
| ln_1p | 0.904 | 0.851 | 16.8 |
| powf | 1.529 | 1.104 | 39.5 |
| sin | 0.927 | 0.843 | 23.1 |
| cos | 0.991 | 0.884 | 25.0 |
| atan | 0.958 | 0.735 | 16.6 |
| tanh | 0.761 | 0.162 | 18.1 |
| sinh | 0.943 | 0.202 | 16.5 |
| cosh | 0.800 | 0.168 | 13.6 |
| cbrt | 0.454 | 0.449 | 13.4 |

Before the speed changes: `tanh` 1.35 to 1.50, `sinh` 1.69 to 1.72, `sin`
1.12 to 1.19, `cos` 1.15 to 1.21. Earlier single runs of `powf`: 1.36 to 1.55
(load dependent).

## Decisions

- 2026-12-08: Henry, decision 2026-12-08-005: R5/R6 1.70 for every function (Windows `sin` 1.567, `cos` 1.500, `ln_1p` 1.223); Windows against Linux stays 1.35.
- 2026-12-08: sources libm 0.2.11 (not newer: newer `cbrt` needs FMA).
- 2026-12-08: AOR licence used as MIT (upstream dual licence).
- 2026-12-08: `floor` from `std` in `rem_pio2_large` (exact IEEE operation,
  same bits everywhere).
- 2026-12-08: no runtime FMA path: it needs unsafe (`target_feature`) and
  would give other bits than the non-FMA path.

## Rejected approaches

- `mul_add` / FMA: other bits than CPUs without FMA (R3).
- libm 0.2.16 `cbrt` (CORE-MATH port): uses FMA.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (Linux, `916cc99`, with 009) | 666 passed, 0 failed, 4 ignored (golden 73/73) |
| `cargo test --release --locked -p lohuwika-math` | reference 12, special 9, bits 2, `powi_bits`, `maths_check`: all passed |
| same, Windows GNU cross build under wine; CI windows-latest run 48083947624 | all passed |
| `cargo +1.80.0 test --release -p lohuwika-math` (own workspace) | all passed |

## Test changes

- None in 005. 009 has TC-009-1 and TC-009-2.

## Not verified, open points

- C13 on Windows not reported (Rust 1.80 build; Linux passes, crate has no
  platform code).

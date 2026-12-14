# 029 - Stepwise engine - Eval

## Setup

Windows GNU: linker as in [TESTING.md](../../docs/TESTING.md). New `CARGO_TARGET_DIR`. Checksums and instruction counts as in [ticket 007](../archive/007-fewer-matrix-copies/eval.md).

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | Doc test and unit test: `start`, `advance_to(t)`, `result()` on RC circuit | `v(out)` at t = tau equals `1-exp(-1)` within 1e-3 |
| C2 | R1 | negative | `advance_to` before `start` | `E0352` text exact |
| C3 | R2 | positive | Checksums of 5 bench cases, golden and CLI golden tests | equal to Base / passing |
| C4 | R2 | negative | Test that flips one bit of one state value after `restore` | resulting samples differ from the reference (test detects it) |
| C5 | R3 | positive | 7 pieces vs one run with the same breakpoints, 3 circuits (RC, diode chain, MOS bank 4) | all samples bit-identical |
| C6 | R3 | negative | `advance_to` backwards | `E0350: advance_to: time ... is before current time ...` |
| C7 | R4 | positive | Snapshot at 40 %, run to 100 %, restore, run again | second pass samples bit-identical to first |
| C8 | R4 | negative | `restore` of snapshot from another circuit | `E0351` text exact, state unchanged |
| C9 | R4 | positive | Circuit with a noise source (after #011) or RNG-using device present in tests; else a stateful switch circuit | restore reproduces events and samples |
| C10 | R5 | positive | Snapshot cloned, original `Transient` advanced, clone restored | equals state at snapshot time |
| C11 | R5 | negative | `restore` twice from one snapshot | both give identical runs; snapshot not consumed |
| C12 | R6 | positive | Instructions `bench_circuits`, all 5 cases | total <= 102 % of Base |
| C13 | R6 | negative | `snapshot()` timing `bench_mos_bank_32`, median of 5 | < 1 ms; test fails above |
| C14 | R1 | negative | Singular circuit mid-run | `E0353`, `restore` to earlier snapshot works afterwards |

## Required tests

- `step029_c01` ... `step029_c14` in `crates/lohuwika-core/tests/stepwise.rs`; golden and CLI golden tests.

## Done when

- All checks pass; fmt, clippy, deny, libcheck commands of TESTING.md pass. E-codes have explain text and negative test.

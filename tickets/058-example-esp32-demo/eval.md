# 058 - Example: ESP32-S3 demo circuit with firmware co-simulation - Eval

## Setup

Linux. lohuwika-emu `dev` built incl. QEMU (emu fetch scripts), `esp32s3-demo.elf` from emu#020. `cargo build --release --locked`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R2 | positive | start emu with demo ELF, then README command | exit 0, all checks `PASS` |
| C2 | R2 | negative | change LED resistor to 33 Ω in a temp copy | exit 3, LED current check `FAIL` |
| C3 | R3 | positive | follow README on clean checkout | same check table as README |
| C4 | R3 | negative | run without emu | exit 1, `error E1020` as README says |
| C5 | R4 | positive | `--report json` vs `expected.json` | all measured values within 1 % |
| C6 | R4 | negative | edit one value in a temp copy of `expected.json` by 5 % | comparison test fails |
| C7 | R1 | negative | temp copy without GPIO4 RC | example test fails on missing `btn` line |

## Required tests

- `all`; example test in `speed_slow`.

## Done when

- All checks pass on Linux CI job `emulators`.

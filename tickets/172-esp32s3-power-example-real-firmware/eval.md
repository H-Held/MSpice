# 172 - ESP32-S3 power example on real firmware - Eval

## Setup

Emulator with emu#063 and emu#064, `examples/esp32s3-power/` as in 106.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R2 | positive | `lohuwika run` of the example with firmware, no `--power` | all checks PASS |
| C2 | R2 | negative | firmware without the light sleep | check of the current drop FAILS |
| C3 | R3 | positive | stimulus part of 106 | unchanged, PASS |

## Required tests

- One test per check, in addition to all fast tests.

## Done when

- All checks and required tests pass.

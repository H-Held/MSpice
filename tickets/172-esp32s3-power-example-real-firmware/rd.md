# 172 - ESP32-S3 power example: light sleep and radio from real firmware

- Status: blocked
- Difficulty: medium (example, checks and test move from the stimulus file to firmware)
- Task: none
- Requested by: Henry (answer to 106, 2026-12-17)
- Locked by: none
- Base: dev
- Branch: ticket/172-esp32s3-power-example-real-firmware
- Merge into: dev
- Needs: 106 (done), emu#063, emu#064
- Related: 106
- Decision: [106 example](../../decisions/closed/2026-12-16-106-esp32s3-power-example.md)
- Version impact: Z

## Goal

In 106 the example checks light sleep, the TX pulse and the 3.0 V at the chip with a
stimulus file, because the emulator does not report these states yet. Once it does
(emu#063, emu#064), the real firmware should drive them.

## Requirements

- R1: Firmware of `examples/esp32s3-power/` enters light sleep after 50 ms and sends one
  Wi-Fi frame; no stimulus file for these states.
- R2: Same checks as in 106: current drop in light sleep at least 80 %, TX peak above
  300 mA, chip pin at least 3.0 V.
- R3: The stimulus file part of 106 stays as an example for runs without firmware.

## Edge cases and errors

- Emulator without the new states: the notice of 106 (state not reported), checks fail with
  a clear text.

## Affected areas

- `examples/esp32s3-power/`, `crates/lohuwika-cli/tests/`, `CHANGELOG.md`.

## Out of scope

- Engine and part changes.

## Decisions and assumptions

- 2026-12-17: from Henry's answer to 106 (option A, follow-up ticket).

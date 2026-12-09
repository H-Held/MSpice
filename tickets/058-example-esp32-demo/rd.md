# 058 - Example: ESP32-S3 demo circuit with firmware co-simulation

- Status: blocked
- Difficulty: medium (example files, CLI reference run, test against emu)
- Task: none
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/058-example-esp32-demo
- Merge into: dev
- Needs: 057 (`--cosim`, `--events` on `dev`); emu#020 (demo firmware on emu `dev`)
- Related: studio#011 (opens this example), 059
- Decision: none
- Version impact: Y

## Goal

The product acceptance names "the ESP32 example". This ticket makes it: one
circuit, one firmware, one config. Same files run in CLI, CI and Studio.

## Requirements

- R1: Folder `examples/esp32-demo/`: `circuit.cir` (3.3 V supply, GPIO2 →
  330 Ω → red LED → GND; UART TX → 10 kΩ to GND; GPIO4 input from RC 10 kΩ /
  1 µF driven by a 0→3.3 V step at 5 ms), `cosim.toml`, `README.md`.
- R2: `circuit.cir` has `.meas` and `.check` (054): LED current max 4–6 mA,
  blink period 2.00 ms ±2 % (toggle every 1 ms). UART text checked by the example test in the `--events` file.
- R3: README: how to get firmware (emu release asset `esp32s3-demo.elf` or
  build from emu `examples/esp32s3/demo`), how to start emu, the exact
  `mspice run` command, expected check table.
- R4: Reference result `examples/esp32-demo/expected.json` (report of 055
  format) for Studio's acceptance check (values match CLI run).

## Edge cases and errors

- Firmware missing: README names the error of emu, not of MSpice; MSpice gives E1020 when emu is not running (from 057).

## Affected areas

- `examples/esp32-demo/` (new), `examples/README.md`, `CHANGELOG.md`, test in `crates/mspice-cli/tests/` (`speed_slow`, Linux).

## Out of scope

- Studio integration (studio#011). New engine features.

## Decisions and assumptions

- 2026-12-09: Example lives in MSpice, firmware lives in emu (licence split: firmware example GPL in emu) (assumed).

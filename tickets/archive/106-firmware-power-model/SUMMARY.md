# 106 - Summary

- Result: done. R1 to R7 met as decided by Henry 2026-12-17 (decisions
  [example](../../../decisions/closed/2026-12-16-106-esp32s3-power-example.md),
  [part names](../../../decisions/closed/2026-12-16-106-mcu-part-names.md)); eval C1 to C16 pass,
  C8 split as decided.
- Merged into: `dev`
- Version impact: Y

## Change

- Format: `[power]`, `[[power_states]]`, `[[peaks]]` (SPEC 13.5), checker and schema.
- Engine: load driver per domain (`Circuit::load_driver`, `Transient::load`), every corner
  of a peak is a time step.
- `run --power <file.csv>`, `power` messages of an endpoint with `part`, notices, E1400 to
  E1402; `.meas` `i_step`, `i_peak`; run report 1.2 with `power_states`.
- Parts `generic_mcu_dual_core_wifi_ble` (ESP32-S3), `generic_mcu_cortex_m4_168mhz` (STM32F4),
  `generic_mcu_cortex_m0plus_64mhz` (STM32G0), `generic_mcu_avr8_20mhz` (ATmega328P):
  values per table in [DATASHEET.md](DATASHEET.md).
- Example `examples/esp32s3-power`: stimulus run (light sleep, TX, 3.0 V) and firmware run
  (`active`, `idle`, CPU clock) with lohuwika-emu `examples/esp32s3/power`.
- `lohuwika report --library <dir>`: the PDF report reads netlists with library parts (R7).
- Library search by real name: Studio already searches `compatible` (studio test
  `search_by_id_compatible_and_description`).
- Docs: `docs/api/power.md`, `cosim.md`, `measurements.md`, `report.md`, SPEC, CHANGELOG.

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` at `a1fa2b3` | 1552 passed, 0 failed, 14 ignored |
| `cargo test --release -p lohuwika-cli --test esp32s3_power -- --ignored` with lohuwika-emu `ec93942` and `power.bin` | 1 passed (C8 with real firmware) |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker) | pass |
| `cargo fmt --all --check`, `lohuwika-libcheck check --deny-warnings library/` | pass, 39 files |

Run time of the firmware run with and without `part`: 6.6 to 7.2 s both, QEMU start dominates.

## Test changes

- TC-106-1: report version 1.1 to 1.2 (`docs/TEST_CHANGES.md`).
- `tests/examples.rs`: the runner passes `--library library` and, when the folder has one,
  `--power power.csv`. Expectations unchanged.

## Open points

- ESP32-S3 radio current: datasheet value of the whole chip minus the CPU idle line at 80 MHz
  (assumed, in the part description). No radio peaks: not in the datasheet.
- STM32G0 `stop`: Stop 0 value; Stop 1 is about 30 times lower, the engine does not read
  `detail`.
- Current does not follow the supply voltage (ATmega328P: 5 V values).
- Light sleep and radio from real firmware: 172 (needs emu#063, emu#064).

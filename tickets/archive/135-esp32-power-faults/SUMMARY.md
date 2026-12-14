# 135 - Summary

- Result: done. Five ESP32 / ESP32-S3 power-on and fault scenarios as
  SPICE netlists through `lohuwika run`, each with a safe and a bad variant:
  hot plug with only ceramic capacitors, UART before power
  (back-powering), 5 V on an ADC pin, VDD ramp against the EN RC, Wi-Fi TX
  peak on a weak supply. Limits as `.meas`/`.check` lines; the bad variant
  must fail with `E1001`. No engine change.
- Merged into: dev
- Version impact: Z (tests and docs only)
- Last complete progress: commit `c95d71a`, `tickets/135-esp32-power-faults/PROGRESS.md`

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-13 | Limits as `.check` in each netlist | Part ratings (070) not done. |
| 2026-12-13 | LDO as `B` source, input current over a 10 mOhm sense resistor | `B` cannot use `i(...)`. |
| 2026-12-13 | Closed-form references (RLC peak, diode equation, RC on ramp, Thevenin) within 1 % | Expected values not copied from the program's output. |
| 2026-12-13 | Limits from the public Espressif datasheets, own wording (VDD 3.6 V abs max, pin VDD+0.3 V, brown-out 2.43 to 2.8 V, 2 mA ESD diode assumed) | No copied datasheet text. |

## Rejected approaches

- TVS on 5 V hot plug: a 5 V TVS clamps far above 6 V, no help.
- Bulk capacitor against the TX droop: needs over 1 mF.

## Tests

Docker (Ubuntu 24.04, rustup stable), release.

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-cli --test esp32_power` | `ok. 16 passed; 0 failed; 0 ignored` |
| `cargo test --workspace --release --locked -- --skip speed_medium --skip speed_slow` | 59 binaries, 591 passed, 2 ignored; `lohuwika-layout --test field` 4 failed without a browser in the container |
| `cargo test --release --locked -p lohuwika-layout --test field` with Chrome installed | `ok. 19 passed; 0 failed` |
| `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean |

After merging `origin/dev` only `tickets/` changed: no new run.

## Test changes

None.

## Not verified, open points

- No damage model, no brown-out/reset model of the chip: the test checks the limits.
- Once 070 is merged: same circuits with `vmax=`/`imax=` on the pins.
- Windows build not run.

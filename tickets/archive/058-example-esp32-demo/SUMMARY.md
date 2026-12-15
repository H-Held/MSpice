# 058 - Summary

- Result: done. `examples/esp32-demo/` (`circuit.cir`, `cosim.toml`,
  `expected.json`, `README.md`) runs the real ESP32-S3 firmware of
  lohuwika-emu `examples/esp32s3/demo`. All eval checks pass locally on Linux.
  No engine change. Open: CI job, see below.
- Merged into: dev (by the main session)
- Version impact: Y
- Last complete progress: commit `37a5e5e` (short),
  `tickets/058-example-esp32-demo/PROGRESS.md`

## Firmware against ticket

Emu `dev` `ec93942`, `main.c`: GPIO2 toggles every 1 ms, UART0 TX GPIO43
115200 8N1 `tick <n>` every 10 ms, GPIO4 rising edge sends `btn`. Pins and
toggle as in the ticket. Two differences:

1. Firmware starts at 43.0 ms (boot). With the ticket's step at 5 ms, GPIO4 is
   high (18.9 ms) before the interrupt is set up. Real run with 5 ms: all
   `.check` PASS, text `tick 0`, `tick 1`, `tick 2`, no `btn`.
2. `lohuwika-emu serve` takes only the flash image `demo.bin`, not
   `esp32s3-demo.elf`: `error EMU018: firmware '...' is not a valid ESP32-S3 flash image`.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-15 | Button step at 48 ms (5 ms after the first GPIO2 edge), run to 70 ms | Difference 1. Ticket goal and C7 need the `btn` line |
| 2026-12-15 | README starts `demo.bin`, names the ELF and why it does not work | Difference 2 |
| 2026-12-15 | LED model `is=8.6e-18 n=2 rs=8.5`: 1.8 V at 5 mA, 2.0 V at 20 mA | Limits 4 to 6 mA stay. 2.0 V at 20 mA as `library/parts/generic_led.toml`. The LED of `led-pwm` (1.89 V at 4 mA) gives 3.98 mA by calculation, below the limit |
| 2026-12-15 | `r_out` 25 Ohm; GPIO4 thresholds 0.825 V and 2.475 V | Example value of `docs/api/cosim.md`; 0.25 and 0.75 of 3.3 V |
| 2026-12-15 | Third measurement `tbtn` (step to GPIO4 high, 13.6 to 14.2 ms) | Checks the RC; 10 ms * ln 4 = 13.86 ms |
| 2026-12-15 | Same circuit also against the scripted fake endpoint in every test run | Without it CI would check nothing of the circuit: the firmware tests are ignored there |
| 2026-12-15 | Firmware tests `#[ignore = "needs lohuwika-emu ..."]` with env, as C16 of 057 | Visible as `ignored` with reason; `--ignored` without env fails |
| 2026-12-15 | Module `speed_slow`, although about 1.5 s per test | Ticket and eval name `speed_slow`; same as C16 of 057 |
| 2026-12-15 | `expected.json`: `time` not compared | Eval C5 names values; `time` of `max` is any of the equal LED pulses |
| 2026-12-15 | UART text checked from the first GPIO2 edge on | Before it GPIO43 sends the boot ROM log |

## Checks (eval.md)

Real firmware unless named. Tests in `crates/lohuwika-cli/tests/esp32_demo.rs`.

| # | Result |
|---|---|
| C1 | pass: exit 0, 3 PASS |
| C2 | pass: 33 Ohm: `iled` 0.0220404 A FAIL, exit 3, `error E1001: 1 of 3 checks failed`; also with the fake |
| C3 | pass: README command copied from a `git archive` of the branch, same table. The emu part was not run literally: only `demo` was built, with the commands of `build-examples-esp32.sh` |
| C4 | pass: exit 1, no CSV, E1020 text as in the README |
| C5 | pass: real run and fake within 1 % of `expected.json` |
| C6 | pass: each value changed by 5 % is found (exact text), 0.5 % is not |
| C7 | pass: `GPIO43: no line 'btn'`. R3 and C3 replaced by 10 kOhm to ground, so that net `btn` stays. With the net gone: E1025 (tested) |

| Value | Measured | Limit |
|---|---|---|
| `iled` | 4.266 mA | 4 to 6 mA |
| `period` | 2.000003 ms | 1.96 to 2.04 ms |
| `tbtn` | 13.863 ms | 13.6 to 14.2 ms |
| GPIO2 toggle | 27 edges, 0.999962 to 1.000033 ms | 1 ms +-1 % |

4 real runs: CSV and events byte-identical, reports differ only in
`duration_ms`.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | 1389 passed, 0 failed, 13 ignored (120 result lines, exit 0) |
| `cargo test --release --locked -p lohuwika-cli --test esp32_demo -- --ignored --test-threads=1` with env, 3 runs | `ok. 3 passed; 0 failed; 0 ignored; 0 measured; 7 filtered out`, 4.53 s, 4.37 s, 4.26 s |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo fmt --all --check` (Docker, Rust 1.100) | pass |
| `cargo deny --locked check` | `advisories ok, bans ok, licenses ok, sources ok` |

Emulator: QEMU and `demo` built fresh from emu `ec93942` in Docker. Older
builds do not fit: the QEMU object is named `lohuwika-emu` since the rename.

## Test changes

- TC-058-1: `examples_run` runs a folder with `cosim.toml` up to E1020 instead
  of exit 0 (no endpoint there). Row in `docs/TEST_CHANGES.md`, own commit with
  trailer. Board row at merge.

## Not verified, open points

- CI: LoHuWiKa has no job `emulators` (`.github/` is protected), so the
  firmware tests run only by hand. "Done when" names that job.
- emu: `serve --target esp32s3` refuses the ELF that emu#018 and the CI
  artifact deliver. Needs a flash image in the package, or ELF support.
- Windows, macOS: only in CI.

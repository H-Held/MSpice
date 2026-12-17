# 106 - Progress

## State

Done, independent of Q1 and Q2: format and checker (R1 without the real parts), engine current
(R2), stimulus file (R3), notices (R4), peaks of any part (R5), `i_step` and `i_peak` (R6
without the example), report (R7). Docs: `docs/api/power.md`, SPEC 13.5, CHANGELOG.

| Check | State |
|---|---|
| C2 to C7, C9, C11 to C16 | covered by tests with test parts and a scripted endpoint: `crates/lohuwika-cli/tests/power.rs`, `library/tests/invalid/` |
| C1 | open: real parts (Q2, datasheet values) |
| C8, C10 | open: example (Q1) |

## Next

1. Answers to Q1 and Q2.
2. Values from the datasheets of ESP32-S3, STM32F4, STM32G0, ATmega328P, with revision and
   table; part files.
3. Example `examples/esp32s3-power/`.
4. Run with the real emulator; run time with and without `part`.

## Assumptions

- Equal times in the stimulus file are allowed (two domains at once); E1400 only for falling
  times. Other faults of the file: E1401. Unknown `part` in the cosim file: E1402.
- `i_step`: mean in the window after the event minus the mean before. `i_peak`: largest
  absolute value.
- `burst`: `count` triangles in `width_s`. New state reached in 10 ns.
- `power` is offered only to an endpoint with `part`: other runs stay as they are.
- A domain in the stimulus file ignores the messages of the firmware.

## Open questions (Henry)

| # | Question | Proposal |
|---|---|---|
| Q1 | C8 with emu not possible as written: the ESP32-S3 emulator reports only `active`, `idle` and the CPU clock. Light sleep hangs or does not sleep, radio states are not reported (lohuwika-emu `docs/power.md`, Limits) | split the example: firmware run checks active/idle and clock; stimulus file (R3) checks light sleep (-80 %), TX burst (300 mA) and 3.0 V at the pin |
| Q2 | SPEC 4.2: part id `generic_...`, "Never a vendor part number". R1 names ESP32-S3, STM32F4, ... | ids `generic_mcu_<kind>`, real names in `compatible` |

Everything that does not depend on Q1 and Q2 comes first.

## Design

1. Format (`lohuwika-libformat`, SPEC, schema): top-level `[power]` data: supply pins,
   default state per domain, `power_states`, `peaks`. Read like `[inductor]`
   (`part/inductor.rs`, `checker.rs`). Invalid values: existing invalid-field code.
2. Core: second kind of driver next to `pin_driver` (`circuit/drive.rs`): current source
   between two nets with a schedule of current values that grows during the run. Boundaries
   are breakpoints, part of `Snapshot`, so a rollback of the co-simulation takes it back.
   The existing driver has two levels only.
3. Supply current = sum over domains: `current_a` + `clock_scaling_a_per_mhz` * clock, plus
   the peaks of the active states. A domain keeps its state until its next `power`.
4. Co-simulation: engine offers `power`; `Incoming::Power` keeps domain, state, clock and
   detail (only `t` today). The event goes the same way as `edge`, early stop included.
   The endpoint needs a key for its part instance in the cosim file.
5. Stimulus file and `power` messages feed the same function.
6. Then `i_step`, `i_peak`, report (time and energy per state), parts, example.

## Risks

- `clock_hz` is missing on some targets (ESP32, STM32 with HSE): the current then needs a
  default clock from the part data.
- Offering `power` gives more early stops (idle task at every tick): measure the run time of
  `examples/esp32-demo` before and after.
- Part values only from datasheets with revision and table; a value not found stays out.

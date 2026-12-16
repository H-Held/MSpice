# 106 - Progress

## State

Design only, no code yet. Branch from `dev` `38d2766`.

## Open questions (Henry)

| # | Question | Proposal |
|---|---|---|
| Q1 | C8 with emu not possible as written: the ESP32-S3 emulator reports only `active`, `idle` and the CPU clock. Light sleep hangs or does not sleep, radio states are not reported (lohuwika-emu `docs/power.md`, Limits) | split the example: firmware run checks active/idle and clock; stimulus file (R3) checks light sleep (-80 %), TX burst (300 mA) and 3.0 V at the pin |
| Q2 | SPEC 4.2: part id `generic_...`, "Never a vendor part number". R1 names ESP32-S3, STM32F4, ... | ids `generic_mcu_<kind>`, real names in `compatible` |

Everything that does not depend on Q1 and Q2 comes first.

## Design (not tried yet)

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

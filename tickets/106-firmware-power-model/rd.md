# 106 - Supply current follows the firmware: MCU power states, current peaks, tests

- Status: in-progress
- Difficulty: expert (engine side of a new protocol message, current profiles with ns-scale peaks, interaction with decoupling and PDN)
- Task: none
- Requested by: Henry
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/106-firmware-power-model
- Merge into: dev
- Needs: none (010, 057, 097 done)
- Related: emu#028 (endpoints send `power`), 034/101 (decoupling), 049/080 (board PDN), 070 (ratings)
- Decision: [example](../../decisions/closed/2026-12-16-106-esp32s3-power-example.md) (closed: A), [part names](../../decisions/closed/2026-12-16-106-mcu-part-names.md) (closed: A)
- Version impact: Y

## Goal

Henry wants tests that run firmware on STM32, ESP32 and other MCUs and check
that the supply current changes when the firmware does something (sleep,
radio on, clock change), including the short current peaks of the chips, and
that the supply stays inside limits with the decoupling caps as placed.

## Requirements

- R1: Library field `power_states` for MCU parts: list of `{domain, state,
  current_a, optional clock_scaling_a_per_mhz}` and `peaks`: `{domain,
  state, shape (triangle|pulse|burst), peak_a, width_s, repetition_hz}`. Values
  from datasheets as facts. First parts: ESP32-S3 (cpu active/light sleep/deep
  sleep, radio tx/rx), STM32F4 and STM32G0 (run, sleep, stop), ATmega328P.
- R2: Engine: each MCU part draws its supply current from a current source
  whose value follows the received `power` messages (097) of its endpoint,
  plus the configured peaks (for example radio TX bursts). Clock changes
  scale the current.
- R3: Without co-simulation, `power_states` can be driven by a stimulus file
  (time, domain, state) for tests without firmware.
- R4: Unknown `domain`/`state` pair: one notice per pair, current unchanged.
- R5: Component peaks for non-MCU parts: optional `peaks` on any part (for
  example gate drivers, LED drivers, ADCs) with the same shapes.
- R6: Test helpers for `.check`: `i_step(<source>, <t_event>, <window>)`
  returns the current change after an event; `i_peak(<source>, <t1>, <t2>)`.
  Example `examples/esp32s3-power/`: firmware enters light sleep after 50 ms,
  check current drops by at least 80 %; radio TX burst, check peak above
  300 mA `(assumed value from the part data)` and supply at the chip pin
  stays above 3.0 V with the placed caps.
- R7: Report: per MCU the time spent per state and energy per state, in the
  run report (055) and as a check source for 096.

## Edge cases and errors

- `power` message for an MCU without `power_states`: notice `notice: <ref>: no power_states in part data; power message ignored`.
- `power_states` without the `power` capability agreed: states stay at the part's default state, notice once.
- Invalid `power_states` data: libcheck error with the existing invalid-field code.
- Power stimulus file with times not rising: exit 1, `error E1400: power stimulus times must rise (line <n>)`.

## Affected areas

- `crates/lohuwika-libformat`, engine co-sim code (057), `library/` MCU parts, `examples/esp32s3-power/`, `docs/api/cosim.md`, `CHANGELOG.md`.

## Out of scope

- Endpoint side (emu#028). Board PDN extraction (049/080).

## Decisions and assumptions

- 2026-12-11: Henry: "auch für alle Komponenten wo es so ist" → R5 peaks on any part.
- 2026-12-11: E1400 to E1409 reserved (assumed).
- 2026-12-11: Decoupling distance is checked by 034/101; this ticket checks the electrical result at the pin.
- 2026-12-15: blocked by 010: R2 needs MCU parts as instances, the engine cannot instantiate library parts yet.
- 2026-12-17: Henry: example split (A). Firmware run: `active`, `idle`, CPU clock; stimulus
  file: light sleep, TX pulse, 3.0 V. Real firmware for the rest: 172 (needs emu#063,
  emu#064).
- 2026-12-17: Henry: part ids `generic_mcu_...`, real names in `compatible` (A). The library
  search also searches `compatible`.

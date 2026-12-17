# 106 - Supply current follows the firmware - Eval

## Setup

`cargo build --release --locked`; lohuwika-emu built with emu#028 for C8/C9;
stimulus-only checks need no emu.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `lohuwika-libcheck library/` | MCU parts with `power_states` pass |
| C2 | R1 | negative | temp copy with `current_a = -1` | libcheck fails with the invalid-field code, names `current_a` |
| C3 | R3 | positive | stimulus: cpu active → light_sleep at 10 ms | supply current changes at 10 ms to the part value ±1 % |
| C4 | R2 | positive | stimulus: clock 80 → 240 MHz | current scales by `clock_scaling` ±1 % |
| C5 | R4 | negative | stimulus with state `turbo` | one notice, current unchanged |
| C6 | R5 | positive | gate driver part with `peaks` pulse 2 A, 50 ns, 100 kHz | `i_peak` 2 A ±2 % |
| C7 | R6 | negative | `.check` on `i_step` expecting drop where none happens | check FAIL |
| C8 | R2, R6 | positive | `examples/esp32s3-power/` with emu | all `.check` PASS |
| C9 | R2 | negative | same, emu without `power` capability | notice once, current at default state, sleep check FAIL |
| C10 | R6 | negative | example with the decoupling cap removed | pin voltage check FAIL |
| C11 | R7 | positive | run report | time and energy per state; sum of times = run time ±1 step |
| C12 | - | negative | `power` for a part without `power_states` | `notice: U1: no power_states in part data; power message ignored` |
| C13 | R3 | negative | stimulus file with unsorted times | exit 1, `error E1400: power stimulus times must rise (line <n>)` |
| C14 | R4 | positive | stimulus with known states only | no notice |
| C15 | R5 | negative | part without `peaks` | no peak current added (`i_peak` equals DC value ±1 %) |
| C16 | R7 | negative | run without any MCU part | report has no power-state section, exit 0 |

## Required tests

- `all`

## Done when

- All checks pass; docs and CHANGELOG (Y).

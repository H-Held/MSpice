# Supply current per power state (`--power`)

Supply current of a microcontroller follows its power state: sleep, clock, radio.
States come from the firmware ([co-simulation](cosim.md)) or from a file. Current
peaks work for every library part. Ticket: LoHuWiKa#106. Part data:
[SPEC.md](../../library/SPEC.md) section 13.5.

```spice
* microcontroller goes to sleep
V1 in 0 3.3
R1 in vdd 0.1
C1 vdd 0 10u
XU1 vdd 0 generic_my_mcu
.tran 10u 100m
.meas tran drop i_step i(XU1) at=50m window=5m
.meas tran peak i_peak i(XU1)
.check drop max=-40m
.end
```

```sh
lohuwika run --library my-parts --power states.csv mcu.cir
```

## Parts

Microcontrollers of the library (`library/parts/loads/`, category `load/mcu`). State names
as the emulator lohuwika-emu reports them; values and sources in the part files.

| Part | `compatible` | Domain `cpu` | Domain `radio` |
|---|---|---|---|
| `generic_mcu_dual_core_wifi_ble` | ESP32-S3, ESP32-S3FH8 | `active`, `idle` (clock), `light_sleep`, `deep_sleep` | `off`, `rx`, `tx` |
| `generic_mcu_cortex_m4_168mhz` | STM32F405, STM32F407 | `run`, `sleep` (clock), `stop`, `standby` | - |
| `generic_mcu_cortex_m0plus_64mhz` | STM32G071 | `run`, `sleep` (clock), `stop`, `standby`, `shutdown` | - |
| `generic_mcu_avr8_20mhz` | ATmega328P | `active`, `idle` (clock), `power_down` | - |

Search by the real name: Studio's library browser also searches `compatible`.
Example with firmware and with a stimulus file:
[examples/esp32s3-power](../../examples/esp32s3-power/README.md).

## Stimulus file

CSV, first line fixed, `#` starts a comment line:

```text
time_s,part,domain,state,clock_hz
0,XU1,cpu,active,240e6
0.05,XU1,cpu,light_sleep,
0.08,XU1,radio,tx,
```

- `part`: instance name, not case sensitive; inside a part `xboard.u1`.
- `clock_hz` may be empty: the last clock given for the domain stays, else the one of the
  part data.
- Times must not fall; equal times are allowed. Rows at or after the stop time do nothing.
- Before its first row a domain is in its default state.

## From the firmware

Key `part` in `[[endpoint]]` of the [cosim file](cosim.md):

```toml
[[endpoint]]
name = "u1"
address = "tcp:127.0.0.1:4000"
part = "XU1"
```

Only then the engine offers the capability `power` (a state change stops the engine; without
a part it would cost time for nothing). `--power` works in the same run: domains in the file
follow the file, the others the firmware.

## Current

- Sum over the domains of `current_a` + `clock_scaling_a_per_mhz` * clock, plus the peaks of
  the state. Column and signal `i(<instance>)`.
- A new state is reached in 10 ns. Peaks start with the state. A change of one domain does not
  move the peaks of another one.
- Every corner of a peak is a time step, also with a large `.tran` step.
- The current does not depend on the supply voltage.
- `.op`: default states.

## Report

[Run report](report.md), field `power_states`: time and energy per part, domain and state.

## Messages

| Text | When |
|---|---|
| `lohuwika: notice: <part>: power state '<domain>/<state>' not in part data; current unchanged` | once per pair |
| `lohuwika: notice: <part>: no power_states in part data; power message ignored` | once per part |
| `lohuwika: notice: <part>: power domain '<domain>' follows the stimulus file; power messages ignored` | once per domain |
| `lohuwika: notice: cosim: <endpoint>: endpoint sends no power messages; <part> stays in its default power states` | once per endpoint |

| Code | Text (exit 1) |
|---|---|
| E1400 | `power stimulus times must rise (line <n>)` |
| E1401 | `power stimulus: <problem> (line <n>)`, `power stimulus: cannot read <file>: <reason>`, `<file>: --power needs a .tran analysis` |
| E1402 | `endpoint <name>: no library part '<part>' in the netlist` |

E1403 to E1409 are free for later errors.

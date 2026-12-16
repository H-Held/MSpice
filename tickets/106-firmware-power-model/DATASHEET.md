# Supply currents from the datasheets (R1)

Read 2026-12-16 from the PDFs of the manufacturers. Typical values, 25 °C. "Table" columns are
copied facts; "line" columns are our calculation for `current_a` + `clock_scaling_a_per_mhz`.
Not in part files yet: part names wait for Henry (Q2).

| Part | Document | SHA-256 (start) |
|---|---|---|
| ESP32-S3 | ESP32-S3 Series Datasheet v2.2 | `2d5a7cb7fd55` |
| STM32F407 | DS8626 Rev 12, March 2026 | `1f41b4fa49a9` |
| STM32G071x8/xB | DS12232 Rev 5, June 2025 | `a83ee1377da6` |
| ATmega328P | DS40002061B, 2020 | `b9b9d83cda56` |
| ATmega328P automotive | 7810D-AVR-01/15 | only for 16 MHz |

State names: as sent by the emulator (`docs/power.md` in lohuwika-emu).

## ESP32-S3 (3.3 V)

| State | Table | Condition | Value |
|---|---|---|---|
| `cpu/active` | 5-9 | one core 32-bit data access, other idle, peripheral clocks off | 80 MHz 28.4 mA, 160 MHz 39.9 mA, 240 MHz 51.2 mA |
| `cpu/idle` | 5-9 | WAITI, peripheral clocks off | 80 MHz 22.0 mA, 160 MHz 27.6 mA, 240 MHz 32.9 mA |
| `cpu/light_sleep` | 5-10 | VDD_SPI and Wi-Fi off, GPIOs high-impedance | 240 uA |
| `cpu/deep_sleep` | 5-10 | RTC memory on, RTC peripherals off | 7 uA |
| `radio/tx` | 5-7 | 802.11b, 1 Mbps, 21 dBm, 100 % duty | 340 mA, whole chip |
| `radio/rx` | 5-7 | 802.11b/g/n HT20, peripherals off, CPU idle | 88 mA, whole chip |

Line active: 17.1 mA + 0.1425 mA/MHz. Line idle: 16.6 mA + 0.068 mA/MHz. Both within 1 % at 80,
160 and 240 MHz. 40 MHz is below the line (16.2 and 13.2 mA in the table). One core, because the
emulator reports core 0 only; both cores at 240 MHz: 66.2 mA.

## STM32F407 (3.3 V, peripherals off)

| State | Table | Condition | Value |
|---|---|---|---|
| `cpu/run` | 20 | flash with ART accelerator, or RAM | 168 MHz 40, 144: 31, 120: 26, 90: 20, 60: 14, 30: 8, 25: 6, 16: 5, 8: 3, 4: 2, 2: 2 mA |
| `cpu/sleep` | 22 | | 168 MHz 12, 144: 9, 120: 8, 90: 7, 60: 5, 30: 3, 25: 2, 16: 2, 8: 1, 4: 1, 2: 1 mA |
| `cpu/stop` | 23 | main regulator in run mode, flash in stop mode | 0.45 mA |
| `cpu/standby` | 24 | backup SRAM and RTC off | 2.2 uA |

Line through 30 and 168 MHz: run 1.04 mA + 0.2319 mA/MHz, sleep 1.04 mA + 0.0652 mA/MHz. Run is
up to 14 % too high between 25 and 144 MHz; the table itself is rounded to 1 mA. All peripherals
on, 168 MHz: 87 mA.

## STM32G071 (Run and Stop 3.0 V, range 1, peripherals off)

| State | Table | Condition | Value |
|---|---|---|---|
| `cpu/run` | 25 | fetch from flash | 64 MHz 6.3, 56: 5.5, 48: 5.0, 32: 3.5, 24: 2.8, 16: 1.8 mA |
| `cpu/sleep` | 27 | flash on | 64 MHz 1.8, 56: 1.6, 48: 1.4, 32: 1.0, 24: 0.8, 16: 0.5 mA |
| `cpu/stop` | 28 | Stop 0, HSI off | 100 uA (Stop 1, table 29, RTC off, flash off: 3.4 uA) |
| `cpu/standby` | 30 | RTC off | 0.20 uA |
| `cpu/shutdown` | 31 | RTC off | 33 nA |

Line: run 0.507 mA + 0.0911 mA/MHz (within 9 %), sleep 0.13 mA + 0.0263 mA/MHz (within 11 %).

## ATmega328P

| State | Table | Condition | Value |
|---|---|---|---|
| `cpu/active` | 29-8; 7810D 28.3 | 5 V | 8 MHz 5.2 mA; 16 MHz 9.2 mA (7810D) |
| `cpu/idle` | 29-8; 7810D 28.3 | 5 V | 8 MHz 1.2 mA (7810D: 1.0); 16 MHz 1.9 mA (7810D) |
| `cpu/power_save` | 29-8 | 3 V, 32 kHz on | 0.9 uA |
| `cpu/power_down` | 29-8 | 3 V, watchdog off | 0.1 uA (watchdog on: 4.2 uA) |

Line: active 1.2 mA + 0.5 mA/MHz; idle (7810D only) 0.1 mA + 0.1125 mA/MHz. No table value for
`adc_noise_reduction`, `standby`, `extended_standby`: left out, the run gives the notice.

## Open points

1. Radio currents are for the whole chip, our domains add up. `rx`: CPU idle is stated, so radio
   = 88 mA minus the idle line. The CPU clock of that measurement is not stated. `tx`: CPU state
   not stated at all. The part must name its assumption, or TX stays out.
2. `stop` of the STM32G0: Stop 0 and Stop 1 differ by a factor of 30. The emulator tells them
   apart only in `detail`, which the engine ignores. Stop 0 is the safe (higher) value.
3. The current does not follow the supply voltage: ATmega328P at 4 MHz and 3 V draws 1.7 mA, the
   5 V line gives 3.2 mA.
4. Length and rate of radio bursts are not in the datasheet: no `[[peaks]]` for the radio from
   this source.

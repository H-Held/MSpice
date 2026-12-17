# ESP32-S3 supply current: firmware, light sleep and Wi-Fi TX

The supply current of an ESP32-S3 follows its power state
([docs/api/power.md](../../docs/api/power.md)). Part:
`generic_mcu_dual_core_wifi_ble` (`compatible`: ESP32-S3), values from the
datasheet, see the part file. Ticket: LoHuWiKa#106.

Two runs, because the emulator does not report light sleep and radio states yet
(lohuwika-emu `docs/power.md`, Limits; follow-up: LoHuWiKa#172):

| Run | States from | Checks |
|---|---|---|
| `circuit.cir` | stimulus file `power.csv` | light sleep (current drop), Wi-Fi TX peak, chip supply at least 3.0 V |
| `firmware.cir` | real firmware in lohuwika-emu | current follows `active`, `idle` and the CPU clock |

Supply in both: 3.3 V regulator, 50 mΩ and 1 µH of the supply line, 22 µF and
100 nF at the chip.

## 1. Light sleep and Wi-Fi TX, without firmware

`power.csv`: CPU active at 160 MHz, light sleep at 50 ms, at 60 ms active
again with 1 ms Wi-Fi TX, light sleep from 62 ms.

```sh
lohuwika run --library library --power examples/esp32s3-power/power.csv examples/esp32s3-power/circuit.cir -o power.csv.out
```

Expected table, exit code 0:

```text
name  | value    | unit | min | max    | result
drop  | -0.03966 | A    | -   | -0.032 | PASS
ipeak | 0.3579   | A    | 0.3 | -      | PASS
vmin  | 3.2198   | V    | 3   | -      | PASS
```

- `drop`: 39.9 mA (active, 160 MHz) to 0.24 mA (light sleep): −99 %; the
  limit is a drop of 80 %.
- `ipeak`: TX 318 mA plus the CPU; the radio value is the datasheet value of
  the whole chip minus the CPU, see the part description.
- `vmin`: without the 22 µF capacitor the chip pin falls to 2.17 V at the
  start of TX and the check fails.

## 2. Active, idle and CPU clock, with firmware

Firmware: `examples/esp32s3/power` of
[lohuwika-emu](https://github.com/H-Held/lohuwika-emu). It boots, waits in
WAITI, sets the CPU clock from 160 to 80 MHz and then idles. Build it in a
checkout of lohuwika-emu as for [esp32-demo](../esp32-demo/README.md)
(`scripts/fetch-esp32.sh`, `scripts/build-examples-esp32.sh`), then:

```sh
target/release/lohuwika-emu serve --target esp32s3 --firmware downloads/examples/esp32s3/power.bin --listen tcp:127.0.0.1:4000
```

In a second terminal, in the root of LoHuWiKa:

```sh
lohuwika run --library library examples/esp32s3-power/firmware.cir --cosim examples/esp32s3-power/firmware.toml -o firmware.csv
```

Expected table, exit code 0:

```text
name  | value     | unit | min    | max    | result
iboot | 0.0285    | A    | 0.0275 | 0.0295 | PASS
ifast | 0.0399    | A    | 0.038  | 0.042  | PASS
iidle | 0.0220455 | A    | 0.021  | 0.023  | PASS
vmin  | 3.29602   | V    | 3      | -      | PASS
```

- `iboot`: boot ROM at 80 MHz, active: 28.5 mA.
- `ifast`: active at 160 MHz: 39.9 mA.
- `iidle`: idle at 80 MHz from 60 ms on, short wake-ups every 10 ms: 22.0 mA.

Without `part = "XU1"` in `firmware.toml` the part stays in its default state
(active, 160 MHz): `iboot` and `iidle` fail.

# 057 - SIL-01 engine side: co-simulation with lohuwika-emu endpoint - Eval

## Setup

`cargo build --release --locked`. Scripted endpoint from lohuwika-emu (`lohuwika-emu` bridge base, scripted microcontroller) or a test fake in `crates/lohuwika-cosim/tests/`. Real ESP32 run: lohuwika-emu `dev` built with its fetch scripts (Linux).

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R2 | positive | fake endpoint, `lohuwika run led.cir --cosim led.toml` | handshake ok, exit 0 |
| C2 | R1 | negative | config without `address` | exit 1, error names file, line and missing key |
| C3 | R3 | positive | fake sends `edge` high at 1.000 ms on pin to LED + 330 Ω | `v(pin)` crosses 50 % at 1.000 ms ± max step |
| C4 | R3 | negative | `pwm` 1 kHz 25 %: compare with same edges sent singly | CSV identical within 1e-9 V |
| C5 | R4 | positive | RC on input pin, ramp crossing 1.65 V at 2.300 ms | fake receives `edge` at 2.300 ms ± max step |
| C6 | R4 | negative | noise ±50 mV around threshold inside hysteresis band | no `edge` sent |
| C7 | R5 | positive | fake sends `uart` "A" at 115200 baud | `--events` has 1 byte `0x41`, pin waveform shows start bit, 8 data, stop bit with 8.68 µs per bit ±1 % |
| C8 | R6 | positive | input event before granted time (scripted) | engine restores snapshot, fake receives `restore`, final CSV equals run without rollback within 1e-9 V |
| C9 | R7 | positive | C3 with `--events ev.jsonl` | one line per event, times match C3 |
| C10 | R8 | positive | after any run: list processes and sockets | fake got `bye`, port closed |
| C11 | - | negative | no endpoint listening | exit 1, `error E1020: endpoint u1: cannot connect to tcp:127.0.0.1:<port>: ...` within 6 s |
| C12 | R2 | negative | fake answers protocol version 99 | exit 1, `E1021`, fake got `bye` |
| C13 | - | negative | fake stops answering, `timeout_ms = 500` | exit 1 within 2 s, `E1022`, CSV ends with `# stopped at` |
| C14 | - | negative | fake sends `bye` with code | exit 1, `E1023` with code and text |
| C15 | - | negative | unknown pin, unknown net, two drivers | `E1024`, `E1025`, `E1026` exact texts, exit 1 |
| C16 | - | positive | real ESP32-S3 `blink` from emu examples, LED net, 20 ms (`speed_slow`) | 20 rising edges on LED net, 1 ms period ±1 % |
| C17 | R5 | negative | RC waveform like UART on input pin without `uart_baud` | no `uart` message sent |
| C18 | R6 | negative | input event exactly at `t_acc` | no `restore` sent |
| C19 | R7 | negative | run without `--events` | no events file created |
| C20 | R8 | negative | after C13 timeout: process and socket list | no socket left, fake got `bye` or connection closed within 1 s |
| C21 | R9 | positive | link check `docs/api/cosim.md` | all links valid |
| C22 | R9 | negative | temp copy of `docs/api/cosim.md` with one broken link, link check | check fails and names the link |

## Required tests

- `all`; C16 in `speed_slow`, Linux only.

## Done when

- All checks pass, docs exist, protocol conformance tests of `docs/protocol/` pass.

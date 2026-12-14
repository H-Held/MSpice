# 104 - Interference sources - Eval

## Setup

`cargo build --release --locked`; `lohuwika-libcheck library/`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | mains source into 1 kΩ, `.meas` RMS and frequency | 230 V ±0.5 %, 50 Hz ±0.1 % |
| C2 | R1 | positive | dip 50 % for 100 ms | RMS over the dip 115 V ±2 % |
| C3 | R1 | negative | harmonics 60 % + 50 % | `error E1340: V1: harmonics sum 110 % exceeds 100 %` |
| C4 | R2 | positive | switch-mode load on mains | peak/RMS current ratio > 2.5 (capacitive rectifier) |
| C5 | R2 | negative | dimmer firing angle 0° | current equals resistive load (THD < 1 %) |
| C6 | R3 | positive | EFT into 50 Ω | rise 5 ns ±30 %, duration 50 ns ±30 % |
| C7 | R3 | positive | surge open circuit / short circuit | 1.2 µs ±30 % / 50 µs ±20 %; 8 µs ±20 % / 20 µs ±20 % |
| C8 | R3 | positive | ESD level 2 (4 kV) into 2 Ω target | first peak 15 A ±15 %, rise 0.8 ns ±25 % |
| C9 | R3 | negative | EFT level 10 kV | run ok, notice `notice: ...: level 10000 V outside IEC 61000-4-4 levels` |
| C10 | R4 | positive | conducted RF 10 MHz, 10 V EMF, 150 Ω network into 150 Ω | 5 V carrier ±5 %, AM 80 % ±5 % at 1 kHz |
| C11 | R4 | negative | router source duty 0 % | coupled voltage 0 |
| C12 | R5 | positive | all reference tests | pass |
| C13 | R5 | negative | temp copy: surge front 2 µs | reference test fails, names the parameter |
| C14 | R6 | positive | `lohuwika run examples/emc-immunity/...` | `.check` PASS |
| C15 | R6 | negative | example without TVS diode | `.check` FAIL |
| C16 | - | negative | EFT with `.tran` max step 1 µs | notice `... max step ... too large for rise time ...; reduced`, waveform still meets C6 |
| C17 | R7 | positive | link check of the docs page | all links valid |
| C18 | R7 | negative | temp copy of the docs page with one broken link | link check fails and names it |

## Required tests

- `all`

## Done when

- All checks pass; docs and CHANGELOG (Y).

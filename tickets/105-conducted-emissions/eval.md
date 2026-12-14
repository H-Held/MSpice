# 105 - Conducted emissions: LISN, receiver detectors, limit lines - Eval

## Setup

`cargo build --release --locked`; run `examples/emi-buck/` both variants.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | LISN impedance by `.ac` (065) or a sine sweep | 50 Ω ±5 % above 1 MHz |
| C2 | R2 | positive | `lohuwika emi` on a 1 MHz sine of 1 mV | peak detector 60 dBµV ±0.5 dB at 1 MHz |
| C3 | R3 | positive | pulse train 1 kHz repetition | QP below peak by the CISPR 16 pulse response value for Band B ±1.5 dB |
| C4 | R3 | negative | unmodulated sine | peak, QP, average equal ±0.5 dB |
| C5 | R4 | positive | `--limit cispr32-b` | plot and list use the class B values |
| C6 | R4 | negative | `--limit foo` | exit 2, `error E1352: unknown limit 'foo'; use cispr32-a, cispr32-b, cispr25-5 or a file` |
| C7 | R5 | positive | JSON output | 10 worst margins, verdict per detector |
| C8 | R6 | positive | example with and without filter | worst margin better by ≥ 20 dB with filter |
| C9 | R2 | negative | run of 10 µs | exit 1, `error E1350: run length ... too short for RBW 9 kHz; need at least ... s` |
| C10 | R2 | negative | `--probe nope` | exit 1, `error E1351: node 'nope' not in result '...'` |
| C11 | R1 | negative | LISN impedance at 10 kHz | below 50 Ω (filter part of the LISN), as CISPR 16 curve ±10 % |
| C12 | R5 | negative | signal 20 dB below the limit everywhere | verdict PASS for all detectors |
| C13 | R6 | negative | temp copy of the example with the filter shorted | improvement < 20 dB, example check FAIL |

## Required tests

- `all`

## Done when

- All checks pass; docs and CHANGELOG (Y).

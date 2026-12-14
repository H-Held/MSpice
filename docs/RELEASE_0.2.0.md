# Release 0.2.0 plan: firmware co-simulation and main installer

Second release. Scope: Henry, 2026-12-09. Previous: [RELEASE_0.1.0.md](RELEASE_0.1.0.md)
(agent rules there apply here too). Open release for agents once the
0.1.0 tags exist; its expert tickets start now.

## Goal

- Product acceptance of [PRODUCT_PLAN.md](PRODUCT_PLAN.md#acceptance-of-the-whole-product):
  Studio opens the ESP32 example, starts LoHuWiKa and emu, shows waveforms,
  pins, UART. Values match a CLI run. Failure cases give exact errors.
- Library parts usable in netlists (010).
- Main installer: LoHuWiKa and Studio, emu and eda optional, with SHA-256.

## Gates (Henry)

1. Legal question "Joint installer" in [OPEN_QUESTIONS.md](OPEN_QUESTIONS.md)
   settled. Blocks LoHuWiKa#053 only.
2. Tags as in 0.1.0: only Henry.

## Tickets in 0.2.0

| Repo | Must | Nice to have |
|---|---|---|
| LoHuWiKa | 010, 029, 043, 053, 057, 058 | 060, 062, 070 |
| emu | 010, 020 | 009, 019 |
| studio | 009, 010, 011 | 012 (needs LoHuWiKa#074), 014 if not in 0.1.0 |
| eda | 006 | - |

## Order (waves)

Critical path in **bold**. Waves 1 and 2 may run during 0.1.0.

| Wave | LoHuWiKa | emu | studio | eda |
|---|---|---|---|---|
| 1 now | **029**, 010, 043 | **020**, 010 (LoHuWiKa#043) | - | 006 (eda 001, 005) |
| 2 | **057** (029) | - | - | - |
| 3 | **058** (057, emu#020), 053 (emu#018, 020, gate 1) | - | **009** (007, LoHuWiKa#057) | - |
| 4 | - | - | **010** (008, 009) → **011** (010, LoHuWiKa#058) | - |
| 5 | release steps of 0.1.0, version 0.2.0; plus studio#013 script run again for `esp32-demo.png` (studio#011 adds it); acceptance test results in `docs/release/0.2.0-acceptance.md` (Linux CI and manual Windows run) | | | |

## Later (0.3.0 and after)

Analyses 064–067, 063, 071, 072, 074, Laplace and model tools 078–083, part chain 011–017, MCP 021–028,
layout physics 033–049, studio 005, 006, 012, eda 002–004. Built and merged
any time; release lists come with their plans.

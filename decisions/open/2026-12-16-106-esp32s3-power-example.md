# 106: split the ESP32-S3 power example?

- Ticket: 106
- Asked: 2026-12-16, DennisPockrandt
- Status: open

## Question

Requirement R6 and check C8 of ticket 106 ask for an example in which real ESP32-S3
firmware enters light sleep after 50 ms and sends a radio TX burst. The emulator cannot do
either: it reports only `active`, `idle` and the CPU clock. Firmware that calls light sleep
hangs or does not sleep, and radio states are not reported (lohuwika-emu `docs/power.md`,
Limits). May the example be split into a part with firmware and a part with a stimulus file?

## Why it matters

As written, C8 cannot pass, and the ticket cannot be closed.

## Options

| Option | Consequences |
|---|---|
| A: split. Firmware run checks that the current follows `active`, `idle` and the CPU clock. Stimulus file (R3) checks light sleep (-80 %), TX burst (above 300 mA) and 3.0 V at the chip pin | All limits are tested now. Light sleep and radio are not tested with real firmware |
| B: example waits until the emulator knows light sleep and radio states | Tested with real firmware. Needs new lohuwika-emu tickets and changes to QEMU; 106 stays open until then |

## Recommendation

A. Light sleep and radio states in the emulator can follow as their own tickets.

## Blocked

Example and checks C8 to C10 of ticket 106.

## Can continue

Everything else in 106.

## Answer

Only Henry's explicit answer, with date. Filled in by Henry's AI.

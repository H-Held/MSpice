# 154 - Co-simulation: UART input byte decoded before the frame is complete

- Status: in-progress
- Difficulty: hard (time of an input that is known only after its frame)
- Task: SIL-01
- Requested by: cleanup LoHuWiKa#152
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/154-cosim-uart-input-before-frame-end
- Merge into: dev
- Needs: none
- Related: 057, 123, 143, 148
- Decision: none
- Version impact: Z

## Goal

An endpoint sends a UART byte bit by bit with `edge`; an `in` pin with
`uart_baud` on the same net reads it. Seen 2026-12-16 on `e2efac9` and before
148 (`f53ca5a`): net `drv`, 1 kOhm load, `.tran 1u 300u`, 115200 baud, byte 65
from 50 us. The endpoint gets 255 (58.68 us), 193 (110.76 us) and 65
(128.12 us) and keeps all three, with and without `checkpoint`. The events file
shows only 65 with `checkpoint`. Two wrong notices: `UART frame at ... dropped
(stop bit or parity wrong)` and `input sent late ... (no checkpoint)`.

With two endpoints the same, except without `checkpoint` and the reader first
in the file: one byte 65, at 133.46 us. Sent as one `uart` message the byte
arrives once and correct (50.0007 us, no notice).

Cause (from reading `run.rs`): the window runs to the end of the open frame,
with the pin levels as they are now. The byte is decoded and sent with the time
of its start bit. An output event inside the frame stops the window early, but
the endpoint has accepted the byte already (start bit before `t_e`, DRAFT
section 7). `read_samples` adds the frame notice also in an engine run that is
rolled back.

## Requirements

- R1: An endpoint keeps exactly one byte per frame of the final engine run, with
  its value, with and without `checkpoint`.
- R2: No `UART frame ... dropped` notice from an engine run that is rolled back.
- R3: A `uart` input from a net that no endpoint output changes inside the frame:
  messages, times and CSV unchanged.
- R4: The notice of a late input says `(no checkpoint)` only when that is the
  reason.

## Edge cases and errors

- Frame with a wrong stop bit in the final run: still one notice.
- Several frames without a pause; `8E1`, `8O1`, `8N2`.
- Frame still open at the stop time (144).

## Affected areas

- `crates/lohuwika-cosim/src/run.rs`, `docs/api/cosim.md`.

## Out of scope

- Protocol draft. If R1 needs another time rule for `uart` inputs: decision of Henry.

## Decisions and assumptions

- 2026-12-16: found by review in 152, no error reported by a user.

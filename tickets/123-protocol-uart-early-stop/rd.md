# 123 - Protocol draft: multi-byte `uart` input after an early stop

- Status: in-progress
- Difficulty: easy (one rule in the draft, one example)
- Task: none
- Requested by: Lucas (ultrasonic board simulation of 2026-12-11)
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/123-protocol-uart-early-stop
- Merge into: dev
- Needs: none
- Related: 043 (same file `docs/protocol/DRAFT.md`, merge early), emu#012
- Decision: none
- Version impact: Z

## Goal

`docs/protocol/DRAFT.md` section 7: after an early stop at `t_e` the
endpoint discards pending inputs with `t > t_e`. For `uart`, `t` is the start
bit of the first byte (9.10). mspice-emu splits a `uart` message into one
input per byte and discards every byte that starts after `t_e`, even if the
message started before `t_e`. An engine that follows the text keeps the
message and loses the rest of the bytes; the co-simulation of 2026-12-11 had
to resend the remaining bytes one by one.

## Requirements

- R1: The draft states the rule per byte: bytes whose start bit lies after
  `t_e` are discarded; earlier bytes stay applied. The engine resends the
  remaining bytes as a new `uart` message with the start of the first
  remaining byte.
- R2: Example in section 11 with a 3-byte message cut after the first byte.
- R3: The draft version or change list notes the clarification (no wire
  change).

## Edge cases and errors

- Stop inside a byte frame (after the start bit): the byte stays applied
  (assumed; matches emu).

## Affected areas

- `docs/protocol/DRAFT.md`.

## Out of scope

- Code in mspice-emu (already behaves like R1).

## Decisions and assumptions

- 2026-12-11: emu behaviour read in `mspice-emu/bridge/src/qemu.rs`
  (one `uart` line per byte, `discard <t>`) on emu `dev` `f84a221`.

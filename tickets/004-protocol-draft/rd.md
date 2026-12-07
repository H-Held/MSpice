# 004 - SIL-00 part 1: protocol draft

- Status: in-progress
- Difficulty: hard (interface for several repositories, time model)
- Task: SIL-00
- Requested by: Henry
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/004-protocol-draft
- Merge into: dev
- Needs: none
- Related: MSpice#001, emu stage E0
- Decision: none
- Version impact: Z

## Goal

Draft of the co-simulation protocol. The engine API and emu can be planned
against it. Documentation only, **no code**. SIL-00 stays open: conformance
suite, fake endpoint and final review follow later.

## Requirements

Source: SIL-00 in [TASKS.md](../../docs/TASKS.md) and the draft message set in
[mspice-emu `docs/PLAN.md`](https://github.com/H-Held/mspice-emu/blob/dev/docs/PLAN.md).

- R1: `docs/protocol/DRAFT.md` defines transport (TCP on localhost, Unix socket,
  Windows named pipe) and framing (length-prefixed CBOR, JSON lines for
  debugging): byte order, maximum frame size, timeouts.
- R2: It defines the handshake with version, capabilities and list of available
  targets. No common version: the error names both ranges, as in
  [VERSIONING.md](../../docs/VERSIONING.md).
- R3: It defines the pin map and the time model: integer time unit, horizon from
  `advance`, early stop at the first event. The endpoint never goes back in
  time, except by `restore`. The engine rolls back to its own snapshots.
- R4: It defines every message with direction, fields, types, units, limits and
  one valid JSON example: `hello`, `pinmap`, `advance`, `stopped`, `edge`,
  `pwm`, `pulses`, `sample`, `value`, `uart`, `checkpoint`, `restore`, `bye`.
- R5: It defines a stable code and exact text for each error: wrong version,
  unknown pin, time before the start of the granted horizon, malformed frame,
  oversized frame, timeout. Each has an invalid example or an event sequence.
- R6: The document is marked as a draft. `docs/protocol/README.md` links it.

## Edge cases and errors

- Covered by R5. The document also defines the connection state after each
  error.

## Affected areas

- `docs/protocol/DRAFT.md` (new), `docs/protocol/README.md`, `CHANGELOG.md`.

## Out of scope

- Code, conformance suite, changes in other repositories, final protocol
  version. `SIL-00` is not set to `done`.

## Decisions and assumptions

- 2026-11-29: the draft may still change. So it breaks no public protocol and
  needs no decision by Henry. Before it becomes final, Henry decides.
- 2026-11-29: target list in the handshake, because Studio reads the available
  targets from emu ([product plan](../../docs/PRODUCT_PLAN.md#rules)).

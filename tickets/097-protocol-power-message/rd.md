# 097 - Protocol draft: `power` message for firmware power states

- Status: in-progress
- Difficulty: medium (spec text and conformance vectors only, but it fixes a protocol field set for three emulator back ends)
- Task: SIL-00
- Requested by: Henry
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/097-protocol-power-message
- Merge into: dev
- Needs: none
- Related: 106 (engine uses it), emu#028 (endpoints send it), 043 (same draft file)
- Decision: none
- Version impact: Y

## Goal

The engine shall see when firmware changes the power state of an MCU
(sleep, clock change, radio transmit). Then the supply current in the
simulation follows the firmware. This ticket only adds the message to the
draft, so engine and endpoints can be built in parallel.

## Requirements

- R1: New capability `power` in the capability table of `docs/protocol/DRAFT.md`
  (section 5). Additive: an engine or endpoint without it ignores it (section 5
  rule for unknown capabilities).
- R2: New section 9.14 `power`, endpoint to engine, only with agreed `power`.
  Fields: `t` (ps, same rules as `edge`), `domain` (text, 1..32 chars, for
  example `cpu`, `radio`, `flash`, `adc`), `state` (text, 1..32 chars, for
  example `active`, `light_sleep`, `deep_sleep`, `tx`, `rx`, `idle`),
  optional `clock_hz` (integer > 0), optional `detail` (text ≤ 64 chars,
  for example `tx_power_dbm=20`).
- R3: Section 9.14 says: the engine maps `domain`/`state` to currents from
  the part's library data; unknown pairs give one notice in the engine, not
  a protocol error.
- R4: Error rules: without agreed `power` the message gives `P0009`; empty or
  too long `domain`/`state` or `clock_hz` ≤ 0 give `P0010`; `t` outside the
  horizon gives `P0003`/`P0007` as for `edge`.
- R5: Conformance examples (JSON lines) for one valid `power` message and one
  per error in R4. Draft changelog and `CHANGELOG.md`. Draft version stays 0.

## Edge cases and errors

- Two `power` messages for the same `domain` at the same `t`: the later one
  wins; stated in 9.14.
- `power` before `pinmap`: `P0008` (existing state rules).

## Affected areas

- `docs/protocol/DRAFT.md`, its conformance vectors, `CHANGELOG.md`.

## Out of scope

- Engine code (106) and endpoint code (emu#028).
- Existing messages and codes stay unchanged.

## Decisions and assumptions

- 2026-12-11: free text for `domain`/`state` instead of a fixed list, so new
  targets need no protocol change (assumed).
- 2026-12-11: no new error code; P0003, P0007, P0008, P0009, P0010 cover all cases (assumed).

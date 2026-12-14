# 043 - Protocol draft: error code for endpoint-internal errors; rule for `advance` to now

- Status: in-progress
- Difficulty: medium (draft text, error table, conformance examples; no engine code)
- Task: SIL-00
- Requested by: Henry
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/043-protocol-endpoint-error
- Merge into: dev
- Needs: none
- Related: emu#005, emu#010 (uses the new code), SIL-01
- Decision: emu `decisions/closed/2026-12-08-005-avr-pwm-emu012.md` point 2 (2C later)
- Version impact: Z

## Goal

1. An endpoint error that is not a protocol error (example emu `EMU012`: ADC
   channel without node) has no fitting code. `bye` allows only `P0001` to
   `P0013`. emu#005 therefore closes without `bye`; MSpice sees only "connection
   lost". New code fixes that.
2. `advance` with `until` = `t_acc` gives `P0010` (DRAFT 9.3). Every protocol
   error ends the connection. The engine must never send it. Write this down
   as an engine rule, so SIL-01 does not break sessions by accident.

## Requirements

- R1: New code `P0014` in `docs/protocol/DRAFT.md` error table: text
  `endpoint error: <endpoint code>: <message>`, sender endpoint, ends the
  session with `bye` `reason` `"error"`. Endpoint codes (`EMU...`) are free
  text after the prefix. Next free number if `P0014` is taken.
- R2: State table and `bye` section list `P0014` as allowed.
- R3: Section 9.3: sentence "The engine never sends `advance` with `until` equal
  to `t_acc`; to wait without time passing it sends nothing." Plus example in
  section 11 with the `P0010` answer.
- R4: Conformance examples (section 11 or test vectors, as the draft has them):
  one valid `bye` with `P0014`, one `bye` with `P0014` but missing text
  (rejected as `P0010`).
- R5: Changelog of the draft and `CHANGELOG.md`. Draft version stays 0.
- R6: Section 12 (open points): remove both items if listed, else nothing.

## Edge cases and errors

- Endpoint sends `P0014` before `hello` finished: allowed (`bye` is allowed in every state).

## Affected areas

- `docs/protocol/DRAFT.md`, `CHANGELOG.md`.

## Out of scope

- emu code (emu#010). Engine code (SIL-01).

## Decisions and assumptions

- 2026-12-08: Henry: 2A for emu#005 now, 2C (new draft code) as this ticket.
- 2026-12-08: Henry's AI: keep `P0010` for `advance` to now, add engine rule (recommendation of 2026-12-08, accepted).

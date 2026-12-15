# 147 - Co-simulation: endpoint `bye` lost when the next send fails

- Status: in-progress
- Difficulty: medium (race of two connection ends, needs a stable test)
- Task: SIL-01
- Requested by: cleanup LoHuWiKa#143
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/147-cosim-bye-lost-on-send
- Merge into: dev
- Needs: none
- Related: 043, 057, 143
- Decision: none
- Version impact: Z

## Goal

DRAFT 9.13: the engine shows an endpoint error as `P0014` and does not report
the end as lost connection. An endpoint may send `bye` in state `idle` and
close. When the engine then sends several messages (input `edge`, `advance`),
the second write fails and the engine reports the write error instead of the
`bye` already received. Seen 2026-12-15 on `8c6a38c`, 15 of 15 runs (input
pin, endpoint without `checkpoint`, 149-stage RC ladder so that the window
takes long enough):
`lohuwika: error E1028: endpoint e0: connection lost: Broken pipe (os error 32)`
instead of `lohuwika: error E1023: endpoint e0 stopped: P0014 endpoint error:
EMU012: broken`.

## Requirements

- R1: When a send fails, the engine first reads what the endpoint sent before it closed. A valid `bye` there gives E1023 with its code and text.
- R2: No `bye` there: E1028 `connection lost: <reason>` as before.

## Edge cases and errors

- Data there is no `bye` or is broken: E1028 as in R2.
- Reading after the failed send waits at most 1 s.
- Connection reset drops the received data (possible on Windows): E1028 is allowed.

## Affected areas

- `crates/lohuwika-cosim/src/session.rs` `send`, `transport.rs`.

## Out of scope

- Protocol, wording of the codes.
- `bye` received while a reply is due (works).

## Decisions and assumptions

- 2026-12-15: fix at the failed send; no extra read before every send (assumed, cost per window).

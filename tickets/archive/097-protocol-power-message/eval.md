# 097 - Protocol draft: `power` message for firmware power states - Eval

## Setup

Repository checkout; the existing conformance vector test (see `docs/TESTING.md`).

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | read section 5 of `DRAFT.md` | capability table has row `power` with the allowed message |
| C2 | R1 | negative | conformance vector: `hello` with capability `power` on one side only | agreed list has no `power`, handshake succeeds |
| C3 | R2 | positive | vector `{"type":"power","t":1000,"domain":"cpu","state":"light_sleep","clock_hz":80000000}` with agreed `power` | accepted |
| C4 | R4 | negative | same message without agreed `power` | `P0009` text `message 'power' needs capability 'power', which was not agreed` |
| C5 | R4 | negative | `domain` = "" | `P0010` text `invalid value for 'domain' in 'power': ...` |
| C6 | R4 | negative | `clock_hz` = 0 | `P0010` for `clock_hz` |
| C7 | R4 | negative | `t` after `until` | `P0007` |
| C8 | R3 | positive | read 9.14 | states mapping to library data and the notice for unknown pairs |
| C9 | R5 | positive | conformance vector test | all new vectors pass |
| C10 | R5 | negative | temp copy: change expected code of C5 vector to `P0004` | vector test fails |
| C11 | - | positive | link check of `DRAFT.md` | all links valid |
| C12 | R2 | negative | vector `power` with `domain` of 33 chars | `P0010` for `domain` |
| C13 | R3 | negative | read 9.14 | no sentence makes an unknown `domain`/`state` pair a protocol error |
| C14 | R4 | positive | vector `power` with `t` inside the horizon and agreed `power` | accepted, no error |

## Required tests

- conformance vector test, link check.

## Done when

- All checks pass; changelog entries present; no existing message changed.

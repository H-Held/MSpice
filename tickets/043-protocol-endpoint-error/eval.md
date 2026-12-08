# 043 - Protocol draft: endpoint error code - Eval

## Setup

Read `docs/protocol/DRAFT.md` on the branch. Link check as in other docs tickets.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R2 | positive | read error table, state table, `bye` section | `P0014` in all three with text `endpoint error: <endpoint code>: <message>` |
| C2 | R1 | negative | search draft for another code with the same number | none; codes stay unique |
| C3 | R3 | positive | read 9.3 and section 11 | engine rule sentence present; example with `P0010` answer |
| C4 | R4 | positive | valid `bye` example with `P0014` | parses as JSON, fields as table |
| C5 | R4 | negative | example `bye` `P0014` without text | draft states answer `P0010` |
| C6 | R5 | positive | link check over `docs/` | all links valid |
| C7 | R5 | negative | temporary copy with a broken link to `#p0014` | link check reports it |

## Required tests

- link check of `docs/`; all fast tests.

## Done when

- All checks pass. emu#010 can start.

# 143: should `lohuwika run` print the warnings of the engine?

- Ticket: 143 (cleanup, merged; finding K4)
- Asked: 2026-12-15, DennisPockrandt
- Status: open

## Question

The engine sets `SimResult::warning`, for example for a coarse fixed step or
when no operating point was found and the transient starts from 0 V.
`lohuwika run` does not print it. Should it?

## Options

| Option | Consequences |
|---|---|
| A: print as `warning: <text>` on standard error, exit code unchanged | User sees doubtful results. New output, so a new ticket with tests |
| B: no change | Output as today, the user does not learn it |

## Recommendation

A.

## Blocked

Nothing.

## Can continue

Everything.

## Answer

Only Henry's explicit answer, with date. Filled in by Henry's AI.

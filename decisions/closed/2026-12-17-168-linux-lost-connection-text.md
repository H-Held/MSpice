# 168: second text for the lost connection test on Linux too

- Ticket: 168
- Asked: 2026-12-17, DennisPockrandt
- Status: closed

## Question

R2 of 168 allows the second way (accept the send text or the receive text) on Windows only:
"Linux keeps its exact text". CI with 200 repeats (branch
`ticket/168-windows-test-fixes--repeat`, commit `3598006`) failed once on ubuntu too, with the
receive text `error P0004: malformed frame: missing field 'reason' in 'bye'`: the send after
the close still succeeded, the read found the `bye` without `reason`. Linux races as well,
only more rarely (1 of 600 runs in CI, 0 of 600 locally). May the test on Linux also take the
receive text of its last words?

## Why it matters

R1 asks for 200 of 200 on Linux. With the Linux text alone that fails now and then in CI.

## Options

| Option | Consequences |
|---|---|
| A: every system takes exactly the send text (Linux: `Broken pipe (os error 32)`) or the receive text of the same last words; the receive texts are fixed by a new test with a fixed close point | R1 met on Linux and Windows. Linux accepts a second text (one per last words, exact) |
| B: Linux keeps only `Broken pipe` | As R2 says. The test fails on Linux about once in 600 runs |

## Recommendation

A. Implemented on `ticket/168-windows-test-fixes` (`e422d90`), test change TC-168-1.

## Blocked

Merge of 168.

## Can continue

Everything else.

## Answer

2026-12-17, Henry: option A. Every system accepts exactly the send text (Linux:
`Broken pipe (os error 32)`) or the matching receive text for the same last words; the
receive texts are fixed by the new deterministic test (`TC-168-1`, commit `e422d90`).


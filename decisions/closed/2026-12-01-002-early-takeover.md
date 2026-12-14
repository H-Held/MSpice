# Takeover of `rust` before the release

- Ticket: 002
- Asked: 2026-12-01, H-Held
- Status: closed

## Question

On GitHub, `main`, `dev` and `rust` have pointed to `49d1984` since 2026-11-30.
The rules and tickets of 2026-11-29 were not on GitHub yet. Does Henry accept
this takeover afterwards, and may the checks C7 and C8 of LoHuWiKa#002 be replaced?

## Why it matters

C7 and C8 require Henry's written release before the push to `main`. They can no
longer pass. Protected files changed too: `AGENTS.md`, `deny.toml`, `.github/`.
Henry has not reviewed these changes yet. On 2026-12-01 Henry said that `rust`
should now be the new `main` and `dev`. This did not cover the checks or the
review of the protected files.

## Options

| Option | Consequences |
|---|---|
| A: accept the code on `main`. Henry reviews the protected files. C7 and C8 then apply to the next push to `main` | No force-push or revert. The exception is documented |
| B: undo the takeover on `main` with a normal revert until everything is green | `main` contains C++ again. Later merges get harder |

## Recommendation

A. The old tips are contained in `49d1984`, so no history was lost.

## Blocked

Acceptance of LoHuWiKa#002 and the next push to `main`.

## Can continue

Local work on `dev`.

## Answer

2026-12-01, Henry: option A. Henry's words (German): "2A ja das war meine
Anweisung" (2A yes, that was my instruction).

Still open: Henry's review of the protected files, and Henry's release of the next
push to `main`.

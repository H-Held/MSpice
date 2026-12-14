# Negative checks C7 and C9 of LoHuWiKa#007

- Ticket: 007
- Asked: 2026-12-08, DennisPockrandt
- Status: closed

## Question

The negative checks C7 and C9 of `tickets/007-fewer-matrix-copies/eval.md`
compare a deliberately worse copy with Base. The branch is so far below the
limits of R3 and R4 that the worse copy stays below the limits too. Should C7
and C9 compare the worse copy with the branch instead of Base, or should the
limits of R3 and R4 become tighter, or is the ticket done without C7 and C9?

## Why it matters

"Done when" needs all checks. Changing a check or a limit is Henry's decision.
R1 to R5 pass; no other check fails.

Evidence, callgrind, Docker `rust:1.100-slim-bookworm`, Base `296d788`, branch
`ticket/007-fewer-matrix-copies` `de0bce4`. Details:
`tickets/007-fewer-matrix-copies/PROGRESS.md` on that branch.

| Case | Branch alloc / Base | C7 copy alloc / Base | C7 copy / branch | Branch total / Base | C9 copy total / Base | C9 copy / branch |
|---|---|---|---|---|---|---|
| rc_ladder_10 | 0.178 | 0.240 | 1.35 | 0.871 | 0.899 | 1.03 |
| rc_ladder_100 | 0.169 | 0.230 | 1.36 | 0.748 | 0.881 | 1.18 |
| diode_chain_20 | 0.090 | 0.247 | 2.73 | 0.979 | 0.995 | 1.02 |
| mos_bank_4 | 0.053 | 0.245 | 4.65 | 0.944 | 0.964 | 1.02 |
| mos_bank_32 | 0.037 | 0.313 | 8.45 | 0.844 | 0.936 | 1.11 |

C7 needs `> 0.50` in one case: highest 0.313. C9 needs `> 1.00` in
`rc_ladder_100`: 0.881. The worse copies run as the eval says (one extra
allocation or matrix clone per Newton iteration, not optimised away: counts
rise).

## Options

| Option | Consequences |
|---|---|
| A: C7 and C9 against the branch: C7 alloc ratio `> 1.30` in every case, C9 total ratio `> 1.10` in `rc_ladder_100` | Both pass today (1.35 to 8.45; 1.18). Shows that the counts catch the worse code. Limits of R3, R4 unchanged |
| B: tighter R3 `<= 0.25`, R4 `<= 0.85` in `rc_ladder_100` | C7 (0.313) and C9 (0.881) pass against Base. Tighter limits, little margin for LoHuWiKa#006 on the same file |
| C: ticket done without C7 and C9 | No proof that R3 and R4 catch a regression |

## Recommendation

A. The limits stay as Henry set them; the negative checks prove that the
measurement catches the worse code.

## Blocked

Merge of LoHuWiKa#007. Ticket `paused`, branch complete.

## Can continue

LoHuWiKa#006 from `dev` (rebase on 007 after the merge), all other tickets.

## Answer

2026-12-08, Henry: **option A**. C7 and C9 compare the worse copy with the
branch: C7 alloc ratio copy/branch `> 1.30` in every case, C9 total ratio
copy/branch `> 1.10` in `bench_rc_ladder_100`. Limits of R3 and R4 unchanged.

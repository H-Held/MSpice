# 137: may the golden values of `models_gate_driver_gate` change (not only the sample count)?

- Ticket: 137
- Asked: 2026-12-13, DennisPockrandt
- Status: closed

## Question

Your answer A to `decisions/closed/2026-12-11-119-switch-settling.md` allowed
new sample counts for four golden cases; the question said the values match.
With switch settling three cases do match the old values, but
`models_gate_driver_gate` (15 ohm, 2 nF, backward Euler, 1 ns steps) moves by
up to 3.6e-2 V against the old golden data, far above the golden limit 1e-9.
Against a 1 ps reference run the new values are more accurate. May the new
values of `models_gate_driver_gate` become the golden data?

## Why it matters

Changed golden data need your decision (AGENTS.md). The old data carry the
step error of fixed 1 ns backward Euler steps after the gate switch event.

| Node | max error old vs 1 ps reference | max error new vs 1 ps reference |
|---|---|---|
| `v(G)` | 4.95e-2 V | 2.40e-2 V |
| `v(OUT)` | 1.58e-2 V | 7.6e-3 V |

Samples 10009 -> 10222, Newton iterations 10008 -> 11756. Full table:
`tickets/137-fixed-step-switch-settling/SUMMARY.md` on branch
`ticket/137-fixed-step-switch-settling`.

## Options

| Option | Consequences |
|---|---|
| A: accept the new values of `models_gate_driver_gate` | 137 merges as is; the case is closer to the reference |
| B: no settling after gate driver events, only after `S` | gate driver keeps the old values and ringing; `models_gate_driver_load` and `_gate` unchanged; small currents behind gate drivers stay wrong |
| C: settle, but keep the old golden file for this case and exclude it from the 1:1 check | needs a new comparison rule; not recommended |

## Recommendation

A. The change is a correction toward the reference, not a regression.

## Blocked

Merge of LoHuWiKa#137.

## Can continue

Everything else, including 136.

## Answer

2026-12-13, Henry (mail to Dennis): **option A**. The new values of
`models_gate_driver_gate` become the golden reference. Henry asked to record
old and new values and the comparison with the 1 ps reference here and to
name the change in the commit.

Old and new golden data of `models_gate_driver_gate` (branch
`ticket/137-fixed-step-switch-settling`, commit `d5326c9`, TC-137-1):

| Quantity | old golden | new golden |
|---|---|---|
| samples | 10009 | 10222 |
| Newton iterations | 10008 | 11756 |
| rejected steps | 0 | 1 |
| largest difference new vs old | - | 3.6e-2 V (golden limit 1e-9) |
| difference at shared times | - | 1.3e-6 relative |

Comparison with a 1 ps reference run (largest absolute error over the run):

| Node | old golden vs 1 ps | new golden vs 1 ps |
|---|---|---|
| `v(G)` | 4.95e-2 V | 2.40e-2 V |
| `v(OUT)` | 1.58e-2 V | 7.6e-3 V |

The other three cases of 119 option A (`models_switch`,
`models_gate_driver_load`, `models_switch_timing_fixed`) change only their
sample counts; values at shared times identical.

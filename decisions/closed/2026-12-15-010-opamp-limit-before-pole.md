# Op-amp model is far too slow in a transient

- Ticket: 010
- Asked: 2026-12-15, DennisPockrandt
- Status: closed

## Question

`generic_opamp` limits its target voltage to the supply rails and filters it
afterwards (`tau` = 15.9 ms at the default values). The output can therefore rise by
only 3.5 V / 15.9 ms = 0.22 V/ms at +-5 V. An amplifier with gain 10 and a 0.1 V,
1 kHz input gives 0.11 V peak to peak instead of 2 V. Should we change the model?

## Why it matters

The engine does what the part file says. The only reference test is an `op` test and
passes, so nothing shows the fault. The part says that a slew-rate limit is not modelled.

## Options

| Option | Consequences |
|---|---|
| A: filter first, limit in `out_stage` | Small-signal behaviour as described. Tried on a copy: 1.9997 V peak to peak, `op` test passes. The state runs away in saturation, so recovery is too slow |
| B: A, and a state limit for recovery | Needs a new model feature (format change) |
| C: leave it, document it | Op-amp circuits are right in `.op` only |

## Recommendation

A, with a new `tran` reference test (gain 10, 1 kHz).

## Blocked

Transient results with `generic_opamp`. No check of LoHuWiKa#010.

## Can continue

Everything else.

## Answer

2026-12-15, Henry (mail to Dennis): option A. Change the sentence "no wind-up" in
the part description and document the slow recovery after overdrive. Option B can
be a separate ticket later: [LoHuWiKa#150](../../tickets/150-signal-state-limit/rd.md).

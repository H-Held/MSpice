# Expected value of the capacitor test `esr_step`

- Ticket: 010
- Asked: 2026-12-15, DennisPockrandt
- Status: closed

## Question

The test `esr_step` in `library/parts/generic_capacitor.toml` expects 20 mV +- 1 mV
after 2 ns. Its description says that the capacitor charges by only 9 uV until then.
At the default 100 nF it charges by 1 A * 0.95 ns / 100 nF = 9.5 mV, so the correct
result is 29.5 mV. May we correct the test, and how?

## Why it matters

The part is right, its test is not. `library-test library` fails on this test only.

## Options

| Option | Consequences |
|---|---|
| A: add `params = { capacitance = "100 uF" }` to the test and correct the description (9.5 uV) | Value and tolerance stay. Test shows the ESR alone, as intended |
| B: expected value 29.5 mV, description corrected | Tolerance stays. Test checks ESR and charging together |
| C: leave it | `library-test library` stays red |

## Recommendation

A.

## Blocked

R8 and check C20 of LoHuWiKa#010 for this one test.

## Can continue

Everything else. `library_reference_tests` names this failure with its exact text.

## Answer

2026-12-15, Henry (mail to Dennis): option A. The calculation is right,
1 A * 0.95 ns / 100 nF = 9.5 mV; the description is wrong by a factor of 1000.
The description text is corrected at the same time.

# 109 C5: is the coupled-inductor ripple limit 0.5 +-25 % meant at equal self-inductance?

Question: eval C5 wants ratio 0.5 +-25 % (0.375 to 0.625); at equal self-inductance and k = -0.6 the ideal ratio is at least 0.625 (best case D = 0.5), so the test passes only at the band edge (0.6247 with DCR); which reference do you want?
- A: keep equal self-L, test also checks the formula value 0.625 +-2 % (now on the branch). Honest; C5 band passes only at its edge.
- B: compare against single inductors of equal leakage/transient inductance: ratio about 0.25, C5 band fails; needs a new limit.
- C: change C5 to 0.625 +-10 %: limit change, your decision.
Recommendation: A, then C. Background: docs/parts/inductors.md, "Coupled inductor".

## Answer

2026-12-13, Henry (mail to Dennis): **A, then C**. C5 becomes 0.625 +-10 %;
the limit change is approved.

- A is on `dev` since the 109 merge (formula value 0.625 +-2 %).
- C: LoHuWiKa#136.

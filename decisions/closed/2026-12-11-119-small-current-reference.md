# 119 R2: reference for the small currents: ngspice or the analytic value?

Question: R2 wants `ipropi_adc_avg`/`iout_rms` within 30 % of ngspice; on the reduced netlists of 119 ngspice is itself off (ideal edge: `iout_rms` 1.57 mA, analytic 5.03 mA; LoHuWiKa fixed step after the fix 5.03 mA). Which reference counts?
- A: analytic value or LoHuWiKa adaptive (fine steps) as reference; ngspice only informative. Tests check the analytic values (now on the branch).
- B: keep ngspice 45 as reference: the fix would have to reproduce ngspice's coarse edge; needs the board model (`repro/modelle/` missing) and a limit decision.
- C: wait for the board model, then decide per value.
Recommendation: A. Background: tickets/119-fixed-step-small-currents/SUMMARY.md, "Cause".

## Answer

2026-12-13, Henry (mail to Dennis): **A**, stays as merged. Analytic value
(or LoHuWiKa adaptive with fine steps) is the reference; ngspice only
informative.

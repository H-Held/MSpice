# 119: may `--fixed-step` also settle after switch events (4 golden sample counts change)?

Question: after a B-source jump `--fixed-step` now takes adaptive steps until the ringing has died out (small currents within 0.1 % of analytic); the same after a switch event (`S`, gate driver) fixes `small_current_switch.cir` (7.31 -> 4.92 mA, analytic 4.92 mA) but changes the sample count of `models_switch`, `models_gate_driver_load`, `models_gate_driver_gate`, `models_switch_timing_fixed` (values match). Allowed?
- A: yes: settle after switch events too, new golden sample counts (Test-Change), switch boards get right small currents.
- B: no: switch jumps keep the old fixed-step ringing; only B-source jumps are settled (now on the branch).
Recommendation: A. Background: tickets/119-fixed-step-small-currents/SUMMARY.md.

## Answer

2026-12-13, Henry (mail to Dennis): **A**, including the new sample counts of
the 4 golden tests (`models_switch`, `models_gate_driver_load`,
`models_gate_driver_gate`, `models_switch_timing_fixed`).

- Implementation: LoHuWiKa#137.

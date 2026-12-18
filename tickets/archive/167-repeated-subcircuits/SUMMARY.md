# 167 - Summary

- Result: stop after the study (R1). R2 to R4 not started: the matrix part is 13 to 23 % of
  the solve time; with ideal lanes the best circuit gains 1.15 times, R3 asks 1.15 on 5.
- Own decisions on top of rd.md: stop although 5 of 25 pass the operation count rule
  (rd.md, assumed). Count over instances of `X` lines only (the suggested way); flat
  repetition (`cmos_l1`, `smps_l1`) not counted.
- Merged into: `dev`
- Version impact: none (only the ticket folder; Z planned)
- Last complete progress: none, work done in one session.
- Base commit: `050ee5e` (lock on `dev`). Study tool: `ticket/167-repeated-subcircuits--study`
  `1c226c7` (never merge).

## Study table (R1)

Weighted operations of the plan (4 ITER, 2 STEP, 1 PREP), see PROGRESS.md for the method.
`today`: normal plan. `forced`: inner unknowns of every instance first. `in groups`: share of
`forced` in groups of at least 4 equal lists. `lanes`: `forced` with groups in lanes of 4.
`ops gain`: today / lanes. `matrix`: share of the matrix programs in the solve time (one
core, median of 3). `time gain`: upper limit `1 / ((1 - matrix) + matrix / ops gain)`.

| Circuit | Instances | Groups (size) | today | forced | in groups | lanes | ops gain | matrix | time gain |
|---|---|---|---|---|---|---|---|---|---|
| `cmos_l1_adder6_nand` | 0 | - | 17690 | 17690 | 0 | 17690 | 1.00 | | 1.00 |
| `cmos_l2_counter_decoder` | 0 | - | 25778 | 25778 | 0 | 25778 | 1.00 | | 1.00 |
| `cmos_l3_shift_clock_tree` | 0 | - | 24164 | 24164 | 0 | 24164 | 1.00 | | 1.00 |
| `diode_l1_dickson_pump60` | 0 | - | 15242 | 15242 | 0 | 15242 | 1.00 | | 1.00 |
| `diode_l2_diode_ladder` | 0 | - | 4159 | 4159 | 0 | 4159 | 1.00 | | 1.00 |
| `diode_l3_diode_matrix` | 0 | - | 90085 | 90085 | 0 | 90085 | 1.00 | | 1.00 |
| `filt_l1_mfb_bank24` | 26 | 25, 1 | 3938 | 3938 | 26.7 % | 3182 | 1.24 | 21 % | 1.04 |
| `filt_l2_resonator_chain60` | 0 | - | 3186 | 3186 | 0 | 3186 | 1.00 | | 1.00 |
| `filt_l3_sk_spectrum36` | 37 | 24, 12, 1 | 18032 | 18032 | 27.3 % | 14342 | 1.26 | 13 % | 1.03 |
| `lc_l1_lc_grid2d` | 0 | - | 56470 | 56470 | 0 | 56470 | 1.00 | | 1.00 |
| `lc_l2_lossy_tline` | 0 | - | 7828 | 7828 | 0 | 7828 | 1.00 | | 1.00 |
| `lc_l3_pdn_grid` | 0 | - | 18426 | 18426 | 0 | 18426 | 1.00 | | 1.00 |
| `opamp_l1_inverting_chain20` | 20 | 20 | 76269 | 92535 | 84.4 % | 33945 | 2.25 | 23 % | 1.15 |
| `opamp_l2_follower_ladder20` | 20 | 20 | 76220 | 93560 | 84.9 % | 34010 | 2.24 | 23 % | 1.15 |
| `opamp_l3_inamp_summer_integrator` | 15 | 8, 4, 2, 1 | 59592 | 73372 | 65.5 % | 37354 | 1.60 | 22 % | 1.09 |
| `osc_l1_ring_lc` | 0 | - | 11480 | 11480 | 0 | 11480 | 1.00 | | 1.00 |
| `osc_l2_colpitts_ring` | 0 | - | 16208 | 16208 | 0 | 16208 | 1.00 | | 1.00 |
| `osc_l3_phase_shift_line` | 0 | - | 3024 | 3024 | 0 | 3024 | 1.00 | | 1.00 |
| `rc_l1_grid` | 0 | - | 52679 | 52679 | 0 | 52679 | 1.00 | | 1.00 |
| `rc_l2_coupled` | 0 | - | 13080 | 13080 | 0 | 13080 | 1.00 | | 1.00 |
| `rc_l3_longladder` | 0 | - | 6320 | 6320 | 0 | 6320 | 1.00 | | 1.00 |
| `smps_l1_buck_4phase` | 0 | - | 1798 | 1798 | 0 | 1798 | 1.00 | | 1.00 |
| `smps_l2_buck_3phase_pdn` | 0 | - | 10709 | 10709 | 0 | 10709 | 1.00 | | 1.00 |
| `timer_l1_monostable_ring` | 0 | - | 20135 | 20135 | 0 | 20135 | 1.00 | | 1.00 |
| `timer_l2_pwm_four_phase_buck` | 0 | - | 10541 | 10541 | 0 | 10541 | 1.00 | | 1.00 |

Matrix share in seconds (solve time once, twice): `filt_l1` 0.261 / 0.315, `filt_l3`
1.866 / 2.101, `opamp_l1` 0.820 / 1.008, `opamp_l2` 0.698 / 0.857, `opamp_l3` 0.816 / 0.999.

Decision: **stop**. 5 of 25 pass the operation count, but none reaches the 1.15 times of
R3 in solve time for sure (best: 1.146 with ideal lanes, before any overhead of gathering
slots into lanes).

## eval.md checks

| # | Result |
|---|---|
| C1 | pass: table for 25 circuits, stop |
| C2 | pass: `rc_l3_longladder`: 0 instances, no group |
| C3 to C6 | not run: the study ends the ticket |

## Tests

| Command | Result |
|---|---|
| none | only the ticket folder changes; the study tool is not merged |

## Ideas

- The device part is the larger share (77 to 87 % of the solve time here). Formulas in the
  compiled code (163 R4, decision open) attack it.
- Flat repetition (`cmos_l1`, `smps_l1`) would need graph matching of the stamps, not names.

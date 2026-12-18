# 167 - Progress

## State

Study (R1) done: stop. Archived with the table in `SUMMARY.md`.

## Study (R1), 2026-12-18

Tool on `ticket/167-repeated-subcircuits--study` (`1c226c7`, never merge), on `dev` `050ee5e`
(163 parts 1 to 5 merged):

- `LOHUWIKA_STUDY167=1`: after the normal plan a second order: the inner unknowns of every
  subcircuit instance first, instance by instance, Markowitz inside it (as step 1 of the
  suggested way). Instance of an unknown from the flattened name (`x1.nb`, `q.x1.q4#emitter`,
  branch of a source by its node). Statements per instance (pivots of its rows, back
  substitution included); slots replaced by their first occurrence; equal lists form one
  group. Weighted operations as the plan choice (4 per ITER, 2 per STEP, 1 per PREP
  multiplication or division). Lanes: a group of `g >= 4` costs `ceil(g/4)` copies.
- `LOHUWIKA_STUDY_TWICE=1`: every matrix program (PREP, STEP, ITER) runs twice; the extra
  solve time is the share of the matrix part. One core (`taskset -c 3`), median of 3.
- Netlists: the 25 `class=long` of suite50, `.tran` stop shortened to 1 ns for the count
  (plan only); full length for the share.

Results: see the table in `SUMMARY.md`.

- Only 5 of 25 long circuits contain `X` instances (`filt_l1`, `filt_l3`, `opamp_l1`,
  `opamp_l2`, `opamp_l3`). `cmos_l1` and `smps_l1`, named as candidates, are flat netlists:
  the suggested way does not see their repetition (would need graph matching).
- No pivot left its instance (`fallbacks 0`). The forced order costs 21 to 23 % more
  operations on the op-amp circuits, nothing on the filters.
- By operation count exactly 5 of 25 gain at least 1.15 times (1.24 to 2.25): the rule of
  R1 does not stop the ticket by its letter.
- But the matrix part is only 13 to 23 % of the solve time (the ticket assumed 20 to 40 %).
  Upper limit of the solve-time gain with ideal lanes and no overhead:
  `1 / ((1 - m) + m / gain)`: 1.15 (op-amp chains), 1.09, 1.04, 1.03. R3 asks 1.15 on 5
  circuits: not reachable, not even with a free matrix part (`1 / (1 - m)`: 1.15 to 1.30).
- Decision (assumed, see rd.md): stop after R1.

# 164 - Fast mode with selectable speed, safe for resonators

- Status: in-progress
- Difficulty: hard (step control, accuracy promise, clear texts)
- Task: none
- Requested by: Henry
- Locked by: DennisPockrandt (Claude Code)
- Base: dev
- Branch: ticket/164-fast-mode
- Merge into: dev
- Needs: 162: compiled solver on `dev`
- Related: 160, 117, 118, 018
- Decision: none
- Version impact: Y

## Goal

Henry (2026-12-17): the user can choose a faster, less accurate mode. It is never on by
itself. It is labelled as fast and explains its larger tolerances. Its speed is
adjustable. Resonators and oscillators must not go completely wrong.

## Findings

Measured 2026-12-16 on a Ryzen 9 9900X3D, Windows 11, release build, against `dev`
`ee0ae70`. Suite: `scripts/bench/suite50` (25 short and 25 long netlists), on the
reference branch. Its second independent review is not finished: factors are
intermediate values, measure again before quoting them.

### Where the time goes

- Without `tmax` in `.tran` the import takes `min(tstep, (tstop - tstart) / 50)` as largest
  step (`crates/lohuwika-spice/src/import/directives.rs`, `transient`). `tstep` is meant as
  print step. Other simulators take it only as a hint and make far fewer steps.
- On average 42 % of all steps of the suite stood at the largest step, not at the error limit.
- The default `reltol` is 1e-4. 1e-3 is common elsewhere.
- Only removing `tstep` as limit gives little on circuits whose error control decides: 20
  long circuits 432 ms to 289 ms. With `reltol=1e-3` in addition: 140 ms.

### What goes wrong with loose tolerances

- The trapezoid rule has no damping, but makes each period too long by the factor
  `1 + (w h)^2 / 12`. A filter forgives this. A free oscillator adds it up over all
  periods and is out of phase in the end. Worst signal error without protection: LC ring
  0.9 %, resonator chain 2.9 %, coupled Colpitts oscillators 7.7 %.

### Protection found and tested

Reference branch `ticket/164-fast-mode--reference` (`e66b5e1`), function `oscillation_limit` in
`compiled/run.rs`. Trial switches: `LOHUWIKA_RING=<points per period>`, `LOHUWIKA_GATE`.

1. The step control keeps the last four points anyway. For a sampled sine the third
   divided difference is `-w^2` times the first one, at every phase. So
   `w^2 = -third / first`. An exponential decay gives a plus sign and is ignored. No
   search for peaks or zero crossings is needed.
2. Only changes larger than the tolerance count. The largest `w` over all nodes wins.
3. Only an oscillation that lasts at least 2 periods limits the step. Otherwise every
   switching edge looks like one (first trial: digital circuits became slower). Memory:
   begin and last sight per half octave of the period.
4. The limit is `period / points`. It is never finer than the step the normal tolerance
   would allow. Without this rule four circuits were slower than in normal mode.
5. Sine sources limit the step to a tenth of their period, so that no period is skipped.

### Measured levels

25 long circuits, `tmax = tstop / 50`, `abstol = 1e-6`, total time of the program, median of 3.
Error: nRMS of the worst node voltage against a much finer run, 23 circuits (no usable
reference for `smps_l1`, `smps_l2`).

| Level | `reltol` | points per period | faster | steps | worst node below 0.1 % | below 1 % | resonator chain | LC ring | coupled Colpitts |
|---|---|---|---|---|---|---|---|---|---|
| normal | 1e-4 | - | 1.0 | 1.0 | 21 of 23 | 22 of 23 | 0.08 % | 0.04 % | 1.2 % |
| 1 | 3e-4 | 200 | 2.2 times (1.2 to 28) | 3.3 times fewer | 17 | 21 | 1.1 % | 0.3 % | 6.2 % |
| 2 | 1e-3 | 100 | 2.5 times (1.1 to 30) | 3.8 times fewer | 16 | 20 | 2.2 % | 0.4 % | 5.7 % |
| 3 | 3e-3 | 50 | 2.9 times (1.1 to 34) | 4.7 times fewer | 13 | 19 | 4.2 % | 1.2 % | 13 % |
| no protection | 1e-3 | - | 3.2 times (1.8 to 34) | 4.9 times fewer | 13 | 20 | 2.9 % | 0.9 % | 7.7 % |

- Frequency error of resonator chain and LC ring: at most 1e-4 at levels 1 and 2, at most 2e-4
  at level 3.
- `reltol = 1e-2` (30 points) is too loose: 2 of 25 runs end with `Newton iteration failed`.
  Do not offer it.
- Buck converters against the normal mode: median signal about 0.01 % or less, worst signal
  (feedback nodes) at most 0.7 % at all three levels (`smps_l1`, `smps_l2`).
- Small boost converter `smps_s2` at level 3: `Newton iteration failed` in the compiled
  solver, the general solver repeats the run with the same loose tolerances and its output
  is 8 % off. Same without the protection. Levels 1 and 2 are fine (output 0.03 % or less,
  current sensing node up to 3 %). Suggested: after a Newton failure repeat with the next
  finer level, not with the other solver at the same level.
- Coupled free oscillators miss 1 % already in normal mode. Judge them by period and
  amplitude, not point by point.

### Ideas not tried

- As soon as a lasting oscillation is seen, use the normal tolerance for this stretch. Trial
  with `reltol=1e-4` everywhere and free step: resonator chain 0.4 %, LC ring 0.1 %.
- Correct the frequency: replace `2 / h` by `w / tan(w h / 2)` for circuits with one
  dominant frequency. Exact for this frequency, changes all others slightly.

## Requirements

- R1: `lohuwika run --fast` (level 2) and `--fast=1`, `--fast=2`, `--fast=3`. Without the option
  nothing changes: output byte-identical to Base.
- R2: Netlist option `.options fast=1|2|3` with the same meaning. The command line wins.
- R3: Each level sets `reltol`, `abstol` and points per period as in the table above. Values
  given in the netlist (`reltol`, `abstol`, `tmax`) win over the level.
- R4: Without `tmax` the largest step is `(tstop - tstart) / 50` in fast mode.
- R5: `--max-step <seconds>` sets the largest step by hand, in both modes. It wins over `tmax`.
- R6: Every fast run prints one line to stderr:
  `notice: fast mode, level <n>: reltol <r>, larger errors than normal; resonators and oscillators may drift`.
  The run report (JSON, JUnit, PDF) names the mode and the level.
- R7: `--help` and `docs/api/fast-mode.md` explain in plain words: what becomes less accurate,
  the table with time and error, when not to use it (oscillator frequency, high-Q
  filters, final verification).
- R8: Oscillation protection active at every level. Frequency error on `filt_l2` and `osc_l1`
  at most 1e-4 at levels 1 and 2. Signal error on them at most 1.5 % at level 1, 3 % at level 2.
- R9: No edge of a pulse or PWL source is skipped at any level. No spike above 5 % of the
  signal range that the normal mode shows is missing.
- R10: Long class of suite50 at level 2 at least 2 times faster than the normal mode
  (geometric mean), no circuit slower by more than 5 %.

## Edge cases and errors

- `--fast=0`, `--fast=4`, `--fast=x`: exit 2,
  `lohuwika: error: option --fast needs 1, 2 or 3`.
- `--max-step 0`, negative, not a number: exit 2,
  `lohuwika: error: option --max-step needs a positive time in seconds`.
- `.options fast=7`: exit 1 with file and line, `.options fast: expected 1, 2 or 3`.
- `--fast` with `--fixed-step`: exit 2, `lohuwika: error: --fast cannot be used with --fixed-step`.
- Circuit on the general solver (162, fallback): same tolerances and step limits, protection
  also there or fast mode off with a notice that says so. Never silently without protection.
- Newton failure at a fast level: error text as usual plus
  `; try without --fast or a lower level`.

## Affected areas

- `crates/lohuwika-core/src/sim/circuit/`: `settings.rs`, `compiled/run.rs`, `transient.rs`,
  `waveform.rs` (`step_limit` of sine sources).
- `crates/lohuwika-spice/src/import/directives.rs`, `crates/lohuwika-cli/src/`, reports.
- `docs/api/fast-mode.md` (new), `CHANGELOG.md`, `docs/TASKS.md`.
- Later, own ticket in lohuwika-studio: switch with the same explanation.

## Out of scope

- Other default tolerances, other meaning of `tstep` in normal mode.
- Timings of other simulators: their licences may forbid publishing. Never put them into
  the repository.

## Decisions and assumptions

- 2026-12-17: only on request, labelled, adjustable (Henry).
- 2026-12-17: three levels, level 2 as default of `--fast` (assumed).
- 2026-12-17: an explicit `tmax` in the netlist stays valid in fast mode, because it states an
  intention. The measured factors are without `tmax`; with a small `tmax` the gain is smaller.
  `--max-step` overrides it (assumed).
- 2026-12-17: limits of R8 to R10 from the measurements above (assumed).

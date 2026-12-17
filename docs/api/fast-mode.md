# Fast mode (`lohuwika run --fast`)

Ticket: LoHuWiKa#164. The fast mode trades accuracy for time. It is never on by
itself: only `--fast` or `.options fast=` switch it on, and every fast run says so
on standard error.

```text
$ lohuwika run --fast -o out.csv filter.cir
notice: fast mode, level 2: reltol 1e-3, larger errors than normal; resonators and oscillators may drift
```

## Switching it on

| Where | Form | Meaning |
|---|---|---|
| command line | `--fast` | level 2 |
| command line | `--fast=1`, `--fast=2`, `--fast=3` | level 1 (closest to normal) to 3 (fastest) |
| netlist | `.options fast=1`, `fast=2`, `fast=3` | the same; the command line wins |
| command line | `--max-step <seconds>` | largest step, in both modes; wins over the `.tran` tmax. Units as in the netlist: `2u` |

## What becomes less accurate

| Level | `reltol` | `abstol` | points per period of an oscillation | faster (long circuits) | worst node error below 1 % |
|---|---|---|---|---|---|
| normal | 1e-4 | 1e-8 | - | 1.0 | 22 of 23 |
| 1 | 3e-4 | 1e-6 | 200 | about 2.2 times (1.2 to 28) | 21 of 23 |
| 2 | 1e-3 | 1e-6 | 100 | about 2.5 times (1.1 to 30) | 20 of 23 |
| 3 | 3e-3 | 1e-6 | 50 | about 2.9 times (1.1 to 34) | 19 of 23 |

Factors and errors: 25 long circuits of `scripts/bench/suite50` without `tmax`,
measured 2026-12-16 (LoHuWiKa#164). Your circuit can gain less or more.

- Larger tolerances: each step may be off by about `reltol` of the signal. Over a long run
  the errors of the steps add up.
- Larger steps: without `tmax` in `.tran` the largest step is `(tstop - tstart) / 50`;
  `tstep` is then only the print step. A `tmax` in the netlist stays valid.
- Phase of free oscillations: the trapezoid rule makes each period a little too long. A
  free oscillator adds this up over all periods. Worst signal error on suite50: LC ring
  1.2 %, resonator chain 4.2 %, coupled Colpitts oscillators 13 % at level 3.
- Values you give in the netlist win over the level: `.options reltol=`, `abstol=` and the
  `tmax` of `.tran`.

## Guard against drifting oscillations

At every level the step control looks at the last four points of every node. A sampled
sine has a typical shape there (the third difference is `-(w h)^2` times the first); an
oscillation that lasts at least two periods limits the step to period / points (table
above). The guard never makes the step finer than the normal mode would. Sine sources limit
the step to a tenth of their period. Edges of pulse and PWL sources are hit as in normal
mode.

## When the run gets into trouble

| Case | What happens |
|---|---|
| Newton iteration fails at a level | the run starts again at the next finer level, then in normal mode; `notice: fast mode: Newton iteration failed, result computed at level <n>` |
| circuit runs on the general solver (`--timing` shows `fallback`) | normal mode: `notice: fast mode off: the general solver (<reason>) has no guard against drifting oscillations, result computed in normal mode` |
| `--cosim` or `--power` | normal mode, with a notice |
| other simulation error at a fast level | the usual text plus `; try without --fast or a lower level` |

## Errors

| Case | Message | Exit |
|---|---|---|
| `--fast=0`, `--fast=4`, `--fast=x` | `lohuwika: error: option --fast needs 1, 2 or 3` | 2 |
| `--max-step 0`, negative, not a number | `lohuwika: error: option --max-step needs a positive time in seconds` | 2 |
| `--fast` with `--fixed-step` | `lohuwika: error: --fast cannot be used with --fixed-step` | 2 |
| `.options fast=7` | `<file>:<line>: error: .options fast: expected 1, 2 or 3` | 1 |
| `.options fast=` with `--fixed-step` | `<file>:<line>: error: .options fast: fast mode cannot be used with --fixed-step` | 1 |

## Run report

`--report json` gets `"mode": "fast"`, `"fast_level_asked"` and `"fast_level"` (the
level of the result, `null` in normal mode after a fallback). JUnit gets the same as
`<properties>` of the test suite. Without fast mode the report has none of them
([report.md](report.md)).

## When not to use it

- Frequency or phase of an oscillator: use the normal mode.
- High-Q filters and resonators: their ringing may drift.
- Final verification, sign-off and every result you hand on: use the normal mode.
- Small step-up converters at level 3: one suite50 circuit needed a finer level (the run
  repeats it by itself, see above).

Good uses: a first look, parameter sweeps by hand, checking wiring and start-up.

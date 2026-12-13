# Transient run (`mspice run`)

Options of `mspice run` for the transient solver. Measurements:
[measurements.md](measurements.md); operating point:
[operating-point.md](operating-point.md); run report: [report.md](report.md).

## Step limit (`--max-steps`)

Ticket: MSpice#118. A run stops after a number of step attempts (accepted and
rejected steps). Default: the larger of 3 000 000 and
`100 * tstop / maximum step` (maximum step: `tmax` of `.tran`, else
`min(tstep, (tstop - tstart) / 50)`). The default grows with the run length:
40 kHz switching for 8 s at `.tran 100n 8` gets 8 000 000 000.

```text
$ mspice run --max-steps 1000 r2_step_limit.cir
r2_step_limit.cir: error: simulation failed: maximum step count 1000 exceeded at t = 1.234500e-5 s; raise it with --max-steps
```

- `--max-steps <n>`: `n` whole number >= 1. Applies to adaptive and
  `--fixed-step` runs.
- Default saturates at `u64::MAX`; no overflow for huge `tstop / tmax`.

| Case | Message | Exit | Report code |
|---|---|---|---|
| Limit reached | `<netlist>: error: simulation failed: maximum step count <n> exceeded at t = <time> s; raise it with --max-steps` | 1 | E1013 |
| `--max-steps 0`, not a number | `mspice: error: --max-steps must be a whole number > 0, got '<v>'` | 2 | - |
| `--max-steps` without value | `mspice: error: option --max-steps needs a value` | 2 | - |

`<time>`: simulation time of the last accepted step, 7 significant digits.

## Fixed steps (`--fixed-step`)

Steps of the `.tran` maximum step instead of the adaptive step control.
Shorter steps only where needed:

- Breakpoints of V and I sources (PULSE, PWL corners) and switch events.
- Source ramp into a nonlinear node: half-step check against the linear
  interpolation. A node that jumps inside the step (B source with a
  threshold) is placed to `1e-9` of the maximum step (MSpice#117). A node
  that bends without a jump and never meets the check stops the run:
  `source-ramp interpolation tolerance not reached`.
- Jump of a B source (comparison, step in `time`): the step is redone with
  adaptive steps (`abstol`, `reltol`) until a full maximum step meets the
  error tolerance again, then fixed steps resume (MSpice#119). Without this
  an unresolved LC behind the jump rang at the step rate and a current sense
  rectified the ringing.
- Switch event (`S` element or gate driver changes state): after the event
  step the run settles the same way, adaptive steps until a full maximum step
  meets the error tolerance (MSpice#137, decision
  [2026-12-11-119-switch-settling](../../decisions/closed/2026-12-11-119-switch-settling.md)).
  Without anything reactive behind the switch the steps only grow back from
  the restart step (doubling), a few extra samples per event.

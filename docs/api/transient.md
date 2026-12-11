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

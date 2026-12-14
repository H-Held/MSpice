# Examples

Working circuits to start from. Each folder has `circuit.cir` and a
`README.md` with the command and the expected values. Every netlist has
`.meas` lines with `.check` limits (docs/api/measurements.md), so
`lohuwika run` ends with exit code 0 only when the circuit behaves as described.

| Folder | Circuit | Shows |
|---|---|---|
| [rc-lowpass](rc-lowpass/README.md) | RC low-pass, τ = 1 ms | step response, rise time, exact values |
| [buck-12v-to-5v](buck-12v-to-5v/README.md) | buck converter 12 V → 5 V, 100 kHz, 1 A | switching, start-up, output ripple |
| [led-pwm](led-pwm/README.md) | LED dimmed by 1 kHz PWM through a MOSFET | diode and MOSFET models, average current, duty cycle |
| [opamp-inverting](opamp-inverting/README.md) | inverting amplifier, gain −10 | op-amp as controlled source, sine input |
| [emc-immunity](emc-immunity/README.md) | 5 V regulator, TVS diode, surge 1 kV line-line | interference sources (LoHuWiKa#104), protection check |
| [ci](ci/README.md) | GitHub Action and GitLab CI | circuit tests in CI (LoHuWiKa#056) |

```sh
lohuwika run examples/rc-lowpass/circuit.cir -o rc.csv
```

The test `examples_run` (`crates/lohuwika-cli/tests/examples.rs`) runs every
`examples/*/circuit.cir` with the release build and checks exit code 0, a
`README.md`, at least one `.check` and a run time under 10 s.

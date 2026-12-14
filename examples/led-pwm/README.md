# LED dimmed by PWM

A red LED with a 300 Ω series resistor on 5 V, switched on the low side by
an N-channel MOSFET (M1). The gate gets a 1 kHz PWM signal with 25 % duty
cycle, so the LED is on for 250 µs of each 1 ms.

```sh
lohuwika run examples/led-pwm/circuit.cir -o led.csv
```

| Measurement | Expected | Simulated | `.check` |
|---|---|---|---|
| `ion`: LED current while on (`i(RS)`, max) | (5 V − 1.93 V) / 300 Ω = 10.2 mA | 10.21 mA | 9 mA to 11 mA |
| `iavg`: average LED current | 25 % · 10.2 mA = 2.55 mA | 2.554 mA | 2.2 mA to 2.8 mA |
| `duty_gate`: duty cycle of `v(gate)` | 25 % | 25 % | 24.5 % to 25.5 % |

The LED is a diode model (`is` = 1e-20 A, `n` = 1.8: about 1.93 V at 10 mA),
the MOSFET a level 1 model (`vto` = 2 V, `kp` = 0.5 A/V²); both `.model`
lines are in the netlist. The LED parts of `library/parts` come into
netlists with LoHuWiKa#010. Run time: well under 1 s.

# Buck converter 12 V to 5 V

Step-down converter at 100 kHz with a 1 A load (RL = 5 Ω):

- S1: voltage-controlled switch (`ron` 50 mΩ), driven by the pulse source VG.
  Duty cycle about 45.4 %: 5 V / 12 V plus the losses of diode and switch.
- D1: freewheeling diode (diode model with `cjo` = 100 pF, Schottky-like).
- L1 = 47 µH, C1 = 100 µF: output filter.

```sh
lohuwika run examples/buck-12v-to-5v/circuit.cir -o buck.csv
```

The LC filter rings after start-up (resonance about 2.3 kHz, low damping)
and settles after about 4 ms. All measurements use the window 5.5 ms to
6 ms.

| Measurement | Expected | Simulated | `.check` |
|---|---|---|---|
| `vout`: average `v(out)` | 5 V | 4.987 V | 4.9 V to 5.1 V |
| `ripple`: peak-to-peak `v(out)` | ΔI / (8 · f · C) = 8.5 mV | 8.8 mV | at most 20 mV |
| `iload`: average `i(RL)` | 1 A | 0.997 A | 0.98 A to 1.02 A |
| `iripple`: peak-to-peak `i(L1)` | (12 V − 5 V) · 0.454 / (f · L) = 0.68 A | 0.674 A | none |

Plain SPICE elements only: switch, diode and their `.model` lines are in the
netlist. Run time: about 1 s (release build); the time step is at most 0.1 µs.

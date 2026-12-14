# Inverting amplifier

Op-amp in inverting configuration: Rin = 10 kΩ, Rf = 100 kΩ, gain
−Rf / Rin = −10. Input: sine 0.1 V amplitude, 1 kHz. Output: sine 1 V
amplitude, phase inverted.

```sh
lohuwika run examples/opamp-inverting/circuit.cir -o opamp.csv
```

The op-amp is an ideal voltage-controlled voltage source `E1` with an
open-loop gain A of 100 000 (no supply limits, no bandwidth limit). The
op-amp part of `library/parts` comes into netlists with LoHuWiKa#010.
Closed-loop gain with finite A: −10 / (1 + 11 / A) = −9.9989.

| Measurement | Expected | Simulated | `.check` |
|---|---|---|---|
| `vout_max`: largest `v(out)` from 1 ms to 3 ms | 0.99989 V | 0.99989 V | 0.99 V to 1.01 V |
| `vout_min`: smallest `v(out)` | −0.99989 V | −0.99989 V | −1.01 V to −0.99 V |
| `vout_pp`: peak-to-peak | 1.99978 V | 1.99978 V | 1.99 V to 2.01 V |

Run time: well under 1 s.

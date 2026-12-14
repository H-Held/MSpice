# EMC immunity: surge on a 12 V input

A 5 V regulator on a 12 V supply line gets a surge of 1 kV line-line
(1.2/50 us, combination wave generator, 18 uF coupling, LoHuWiKa#104) at
1 ms. A TVS diode (breakdown 16.7 V) clamps the line; a reverse-polarity
diode and 100 uF hold the regulator input when the line rings below 0 V.
The regulator model is destroyed for good when its input exceeds its
absolute maximum of 40 V (output 0 V).

```sh
lohuwika run examples/emc-immunity/circuit.cir -o emc.csv
```

Plot `time` against `v(in)`, `v(vr)` and `v(out)` from `emc.csv`.

| Measurement | Simulated | `.check` |
|---|---|---|
| `vin_max`: regulator input, largest value after 1 ms | 22.5 V | at most 40 V |
| `vout_min`: output, smallest value after 1 ms | 4.99 V | at least 4.5 V |
| `vout_max`: output, largest value after 1 ms | 4.99 V | at most 5.5 V |

Without the TVS diode (delete the lines `Rtvs` and `Dtvs`) the regulator
input rises to about 87 V, the regulator fails, and two checks fail
(exit code 3). Parts and their limits:
[docs/parts/interference.md](../../docs/parts/interference.md). Run time:
about 2 s.

# RC low-pass

First-order low-pass: R1 = 1 kΩ, C1 = 1 µF, time constant τ = R·C = 1 ms.
A 5 V step at t = 1 ms charges the capacitor along
`v(out) = 5 V · (1 − e^(−(t − 1 ms)/τ))`.

```sh
lohuwika run examples/rc-lowpass/circuit.cir -o rc.csv
```

Plot `time` against `v(in)` and `v(out)` from `rc.csv`.

| Measurement | Expected (exact) | Simulated | `.check` |
|---|---|---|---|
| `v_tau`: `v(out)` at 2 ms (one τ) | 5 V · (1 − 1/e) = 3.1606 V | 3.16062 V | 3.13 V to 3.19 V |
| `rise`: 10 % to 90 % | τ · ln 9 = 2.1972 ms | 2.1972 ms | 2.17 ms to 2.22 ms |
| `vfinal`: `v(out)` at 10 ms (9 τ) | 5 V · (1 − e^−9) = 4.9994 V | 4.99938 V | 4.99 V to 5.01 V |

Tolerance of the checks: about ±1 %. Run time: well under 1 s.

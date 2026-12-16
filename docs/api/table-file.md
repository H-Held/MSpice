# Binary result file: `lohuwika run --format bin`

All rows of a transient run with every bit of the values. Smaller and faster than CSV.

```sh
lohuwika run --format bin -o result.bin circuit.cir
lohuwika convert result.bin -o result.csv
```

`convert` writes exactly the CSV that `run` would have written. Without `-o` it goes to
standard output.

Layout, little endian:

| Offset | Type | Content |
|---|---|---|
| 0 | 8 bytes | magic `LHWKTAB1`, the last character is the format version |
| 8 | `u64` | number of rows `R` |
| 16 | `u32` | number of columns `C`, time included |
| 20 | `u32` | length `H` of the header text, a multiple of 8 |
| 24 | `H` bytes | CSV header line as UTF-8 without line end, padded with spaces |
| 24 + `H` | `f64` x `R` x `C` | values row by row: time in s, voltages in V, currents in A |

The file ends after the last value. Read with NumPy:

```python
import numpy as np
raw = open("result.bin", "rb").read()
rows, columns, head = np.frombuffer(raw, "<u8", 1, 8)[0], *np.frombuffer(raw, "<u4", 2, 16)
names = raw[24:24 + head].decode().rstrip().split(",")
data = np.frombuffer(raw, "<f8", offset=24 + head).reshape(rows, columns)
```

Errors of `convert` (exit code 1, an existing output file stays unchanged):
`not a LoHuWiKa table file`, `table file is damaged or incomplete`.

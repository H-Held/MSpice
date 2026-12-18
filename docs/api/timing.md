# Phase times: `lohuwika run --timing`

One JSON line on standard error after the run. The CSV does not change. Times in seconds.

| Key | Meaning |
|---|---|
| `timing` | format version, `1` |
| `read_s` | netlist and include files, disk to memory |
| `parse_s` | lexer, flattening, import into a circuit |
| `plan_s` | turning the netlist into machine code |
| `solve_s` | operating point and time loop |
| `output_s` | formatting and writing the output |
| `compute_s` | `parse_s + plan_s + solve_s`: netlist in memory to last value handed to the writer |
| `total_s` | whole command in the process |
| `peak_rss_bytes` | peak resident memory (Windows: peak working set), `null` if unknown |
| `solver` | `machine code`, `table` (no machine code for this system), or the backend of the general solver |
| `fallback` | why the general solver did the run, else `null` |
| `unknowns`, `samples`, `accepted`, `rejected`, `newton_iterations` | counters of the run |

Values of `fallback` (LoHuWiKa#162, #163):

| Value | Cause |
|---|---|
| `invalid settings`, `fixed step`, `integration method` | settings: zero step or tolerance, `--fixed-step`, `.options method=euler` or `gear` |
| `breakpoints` | formula that compares `time` with a value, e.g. `B0 a 0 V=(time<1u) ? 0 : 1` |
| `pin drivers` | co-simulation pins |
| `Newton iteration failed` | the compiled run gave up; the general solver runs the whole circuit again |
| `driven source` | load drivers of co-simulation |
| `settling switch` | library `switch` or `comparator`, and only the general solver found the operating point |
| `Early effect` | BJT with `vaf` or `var`, also the library `npn` and `pnp` |
| `saturating inductor`, `gate driver or LED strand` | only through the Rust API of `lohuwika-core` |
| `structurally singular matrix` | no pivot order holds for all step sizes, e.g. a current source into a capacitor with series resistance |
| `empty circuit`, `charge without junction`, `current probe without branch`, `program too large` | rare circuits |
| `step doubling`, `solver option`, `step log`, `no extrapolated start` | only through the Rust API |

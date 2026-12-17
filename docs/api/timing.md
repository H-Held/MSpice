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

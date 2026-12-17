# DC operating point (`.op`)

Node voltages and voltage source currents at DC: the first check of every
circuit. Ticket: LoHuWiKa#061.

```spice
* Divider
V1 in 0 10
R1 in mid 1k
R2 mid 0 1k
.op
.end
```

```text
$ lohuwika run div.cir
name,value,unit
i(v1),-0.005000000012,A
v(in),10,V
v(mid),4.999999997,V
```

## Output

- Netlist with `.op` and without `.tran`: `lohuwika run` prints the CSV
  `name,value,unit` instead of the transient CSV (to standard output or
  `-o <file>`).
- Rows: every node voltage `v(<net>)` in V and every voltage source current
  `i(<name>)` in A, sorted by name. Numbers with 10 significant digits, as in
  the transient CSV.
- Current sign as in the transient CSV: positive from the source's first node
  through the source to its second node (the 10 V source of the divider
  delivers 5 mA: `i(v1)` = −5 mA).
- Netlist with `.op` and `.tran`: the transient as without `.op`.
  `--op-out <file>` also writes the operating point CSV to `<file>`.
  `--op-out` also works without `.op` in the netlist.
- `.op` takes no arguments. `.meas` needs `.tran`.

## Method and values

The operating point uses the code of the transient start: backward-Euler
steps at frozen t = 0 with h growing from 1 ns to 1e6 s (pseudo-transient
continuation). Without `.ic`, `.op` gives exactly the values of the first transient row
(t = 0) of the same netlist; `.options reltol abstol` apply to both.

The engine first tries one direct Newton solve. When that fails and the
continuation converges, standard error gets:

```text
notice: op converged with pseudo-transient continuation
```

### Initial voltages (`.ic`)

`.ic v(<net>)=<value>` (LoHuWiKa#182):

- `.tran` without `uic`: the net is held at the value while the operating point is
  computed, the other nets follow. From the first time step on it is free. The first
  transient row shows the held state.
- `.tran` with `uic`: no operating point, the run starts from the `.ic` values, other
  nets at 0 V.
- `.op` and `--op-out`: `.ic` is not used, only the operating point of the free circuit.
- A net that voltage sources fix at another value, or any behavioural or controlled voltage
  source, keeps the source value. Standard error gets
  `<netlist>:<line>: notice: .ic v(<net>)=<value> ignored: the net is held by a voltage source`.
- A value the circuit does not allow (for example an ideal inductor from the net to a
  source): warning `Operating point not found; ...`, start from the `.ic` values and 0 V.

### Nodes without a DC path

Every node has a helper conductance of 1e-12 S to ground while the operating
point is computed, so a node that only sees capacitors is solvable. It is no
real DC path: 1 uA through it gives 1e6 V (LoHuWiKa#179), 0.5 nA gives 500 V
(LoHuWiKa#181). When the current sources at a node (I, and B or G with a current) could
explain its voltage across the helper, the engine solves once more with 1e-11 S. Such a
node that moves by more than 10 % is held by the helper only: there is no operating point.
`.op` is an error then, `.tran` starts from 0 V with the [warning](transient.md#warnings).

Nodes that only see the leakage of blocking diodes or transistors, or only capacitors,
keep their operating point. Node voltages up to 1 mV are not checked.

### Inductors without resistance

A DC voltage across an inductor without resistance in its loop has no operating point: the
current grows without end (LoHuWiKa#180). When more than 1 uV is left across an inductor,
the engine solves once more with a step of 1e12 s. If more than half of the voltage stays,
there is no operating point: `.op` is an error, `.tran` starts from 0 V and 0 A with the
[warning](transient.md#warnings). With any resistance, even 1 uOhm, the operating point is
taken.

## Errors

| Case | Text on standard error | Exit code | Report code |
|---|---|---|---|
| Newton does not converge | `<netlist>: error E1040: operating point did not converge (largest update <r> at node <n>)` | 1 | E1040 |
| Singular matrix, e.g. two voltage sources in parallel | `<netlist>: error: simulation failed: <engine message>` (as for the transient) | 1 | E1013 |
| A current flows into a node without a DC path, e.g. a current source into a capacitor | `<netlist>: error: simulation failed: operating point: a current flows into a node without a DC path` | 1 | E1013 |
| A DC voltage across an inductor without resistance | `<netlist>: error: simulation failed: operating point: a DC voltage across an inductor without resistance` | 1 | E1013 |
| `.op` with an argument | `<file>:<line>: error: .op: unexpected argument '<arg>'` | 1 | E1012 |
| `--op-out` without file name | `lohuwika: error: option --op-out needs a file name` | 2 | - |
| `--op-out` file not writable | `lohuwika: error: cannot write '<file>'` | 1 | E1013 |

- `<r>`: largest scaled Newton update `|Δx| / (abstol + reltol · |x|)` of the
  last iteration. `<n>`: its node, or the probe name of a branch current
  (`i(<source>)`).
- Floating nodes are reported before the run, as for the transient.

Rust: `lohuwika_core::sim::circuit::Circuit::operating_point`, result
`OpOutcome::Converged(OperatingPoint)` or `OpOutcome::NotConverged`.

# 010 - Progress

Updated: 2026-12-15 21:30 UTC

## State

Code, `run --library`, `library-test`, tests C1 to C23, docs done. 32 reference tests pass,
1 fails (`generic_capacitor esr_step`, wrong expected value, decision open), 8 SKIP.

## Design

Data flow:

```
library dirs -> libformat: load, order, merge, check (exists)
             -> libformat::part::def::PartDef (new: typed view of a checked part)
netlist X card -> flatten: PartInstance {name, nets, part id, raw params, features}
PartInstance + PartDef -> spice::parts::resolve: parameter values, feature set
             -> spice::parts::expand: flat list of items (elements, signals,
                outputs, shorts), recursion into part instances
             -> spice::parts::build: items -> core Circuit
run result   -> spice::parts::present: s(...) columns last, helper nets hidden
```

- Place: `crates/lohuwika-spice/src/parts/`. Not in lohuwika-core as rd.md says: the
  expression compiler lives in lohuwika-spice, which depends on core.
- A netlist without part instances never enters the new modules: same calls into
  the circuit in the same order.
- Names: netlist is case insensitive, the lexer lowers it. Expanded names are
  lower case: element `x1.r2`, node `x1.n1`, nested `x1.u1.r2`. Pins are the
  outer nets, `0` is global. Two names of a part that differ only in case: error.
- Parameters: default -> instance value (SPICE number, evaluated in the scope of
  the card, or quantity inside library files) -> range check -> value expressions
  once at the start. Values that use `time`, `V()`, `I()`: only in expressions of
  sources, signals, outputs.
- Expressions: own parser for SPEC 15 (`parts/expr.rs`), gives the tree of
  `lohuwika_spice::expr`; resolve, fold, compile, gradients are reused. The netlist
  parser does not fit: `^` associates left there, `if`, `round`, `asin`, `acos`,
  `atan2`, n-ary `min`/`max`, `temp` are missing, names lose their case.
- Signal: hidden net `s(x1.sig)`. Without `tau` a behavioural voltage source. With
  `tau` a current source `f` into the net, 1 Ohm and `tau` farad to ground.
- Output: voltage -> behavioural voltage source (+ `r_out`); current -> behavioural
  current source; switch -> hidden 0/1 net and the engine switch.
- `I(pin)`: 0 V source between outer net and pin, only for pins that are used in
  `I()`. `I(element)`: branch current of V, L, B voltage, voltage output.
- `when_disabled = "short"`: both nets become one circuit node, so the voltage
  difference is exactly 0.
- Test bench: `parts/bench.rs`. Each `[[tests]]` entry is a synthetic circuit with
  one part instance, built by the same expansion; probes are compiled with the same
  expression code. CLI only prints.

Follow-ups: 011 adds item kinds (branch, state machine, noise) next to outputs; 012
adds stimulus kinds in the bench and values per parameter set; 106 gives a net
domain to pins: expansion has one place where pins meet nets.

## Next step

Benchmark against base, full run, SUMMARY, CHANGELOG, TASKS.

## Decisions and assumptions

- 2026-12-15: module in lohuwika-spice, not lohuwika-core. Reason above.
- 2026-12-15: names lower case, as all netlist names today (`i(l1)`).
- 2026-12-15: for `primitive` parts the element parameter name is accepted as alias
  of the part parameter it is mapped to 1:1 (`r=1k` for `resistance`). rd.md and eval
  C1 write `r=1k`; the part calls it `resistance`.
- 2026-12-15: further codes of the reserved range: E0209 (part uses something the
  engine does not support), E0210 (bad or double value on the card), E0211 (element
  value rejected by the engine).

## Ideas

None.

## Rejected approaches

- Part -> `.subckt` text -> existing flattening: loses positions, needs the
  expression differences above translated into text, no signals.

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems

None.

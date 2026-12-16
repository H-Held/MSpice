# 010 - Engine instantiates library parts and runs their reference tests - Eval

## Setup

Windows GNU: linker as in [TESTING.md](../../../docs/TESTING.md). New
`CARGO_TARGET_DIR`. Test circuits live in `crates/lohuwika-cli/tests/data/library_parts/`.

```sh
cargo build --release --locked -p lohuwika-cli
./target/release/lohuwika library-test library/
```

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | Netlist: 5 V source, `X1 in out generic_resistor r=1k`, `X2 out 0 generic_resistor r=1k`, `.op`; `lohuwika run --library library/` | `v(out)` = 2.5 V, relative error <= 1e-9 |
| C2 | R1 | negative | Same netlist, part id `generic_nothing` | exit 2 or 1, stderr has `error[E0200]: unknown part 'generic_nothing'` |
| C3 | R1 | negative | `X1 in generic_resistor` (1 node) | `error[E0204]: part 'generic_resistor' has 2 pins, instance gives 1 nodes` |
| C4 | R2 | positive | `generic_capacitor` with `capacitance=10u` (use the part's real parameter name), 1 kOhm series resistor, 5 V step, tran 50 ms | `v(out)` at t = 10 ms (tau = R*C) = 5*(1-exp(-1)) = 3.161 V within 0.5 % |
| C5 | R2 | negative | Resistor with a value below its `min` (use the part's own `min`, minus one decade) | `error[E0202]: parameter 'r' = ... outside [...]` |
| C6 | R2 | negative | `generic_resistor foo=1` | `error[E0201]: unknown parameter 'foo' for part 'generic_resistor'` |
| C7 | R2 | negative | Set an `adjustable = false` parameter (add a temp part in `tests/data` with such a parameter) | `error[E0050]` |
| C8 | R3 | positive | Capacitor with `+esr`, `esr` value 1 Ohm, pulse current into it | step in `v` at pulse edge = I * 1 Ohm within 1 %; with `-esr` no step (below 1e-6 V) |
| C9 | R3 | negative | `+nothing` on a part | `error[E0203]: unknown feature 'nothing' for part '...'` |
| C10 | R3 | positive | Part with `when_disabled = "short"` element (temp part in tests data), feature off | nodes of the element are the same net: `v(a) - v(b)` = 0 exactly |
| C11 | R4 | positive | Subcircuit part (e.g. `generic_motor_dc`) instantiated twice as `X1`, `X2` | CSV has independent columns with prefix `X1.` and `X2.`; both give equal results for equal parameters |
| C12 | R4 | negative | Temp part whose model uses element type `Q9` | `error[E0205]: unknown model element type 'Q9'` |
| C13 | R5 | positive | Part with signal `tau = 1 ms` driven by a 0 to 1 step (temp part) | `s(X1.sig)` at 1 ms = `1-exp(-1)` = 0.6321 within 1 % |
| C14 | R5 | negative | Signal expression refers to unknown name | existing validator error, exit 1, no CSV written |
| C15 | R6 | positive | `lohuwika library-test library/ --part generic_resistor` | stdout `PASS generic_resistor <test>` for each test of that part, exit 0 |
| C16 | R6 | negative | Copy `library/` to a temp dir, change one `value` in `generic_resistor.toml` by +10 %, run `library-test` on the copy | exit 1, line `error[E0206]: part generic_resistor test <name> probe ...: got ..., expected ... (deviation ...)` |
| C17 | R6 | negative | `library-test <dir-without-library.toml>` | `error[E0207]` and exit 1 |
| C18 | R7 | positive | `cargo test -p lohuwika-cli --release --locked library_reference_tests` | passes |
| C19 | R7 | negative | Test `library_reference_tests_detects_wrong_value` runs R6 on the broken copy of C16 | the test asserts the E0206 text and passes |
| C20 | R8 | positive | `lohuwika library-test library/` | every part of kind primitive/subcircuit/behavioral is `PASS`; no tolerance in `library/` changed (`git diff` of `library/` shows no `abs_tol`/`rel_tol` edit) |
| C21 | R9 | negative | `X1 a b generic_fan_4pin ...` | `error[E0208]: part 'generic_fan_4pin': model kind 'load' not supported yet (LoHuWiKa#011)` |
| C22 | R9 | positive | `lohuwika library-test library/` | load and noise parts appear as `SKIP <part> model kind '<kind>' needs LoHuWiKa#011`, none missing from output |
| C23 | R8 | negative | Library copy where one part's model names a node that does not exist; run `library-test` | that part reports `error[E0205]` (exit 1); all other parts still `PASS`, none silently dropped |

## Required tests

- `library_reference_tests`, `library_reference_tests_detects_wrong_value`
- One test per check above (names `lib010_c01` ... `lib010_c23`) in `crates/lohuwika-cli/tests/library_parts.rs`
- Golden test and CLI golden test unchanged and passing.

## Done when

- All checks and required tests pass; `cargo fmt`, clippy, `cargo deny check`, libcheck command of TESTING.md pass.
- Every new E-code has an `explain` text and a negative test.

# 010 - Engine instantiates library parts and runs their reference tests

- Status: in-progress
- Difficulty: expert (new engine layer: flattening, features, hierarchical names, test runner; every later part ticket depends on it)
- Task: LIB-01
- Requested by: Henry
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/010-library-parts-in-engine
- Merge into: dev
- Needs: none
- Related: LoHuWiKa#011 (loads, state machines), LoHuWiKa#012 (stimulus modes); all of 011-017 build on this
- Decision: [esr_step value](../../decisions/closed/2026-12-15-010-capacitor-esr-test-value.md), [op-amp model](../../decisions/open/2026-12-15-010-opamp-limit-before-pole.md)
- Version impact: Y

## Goal

`library/parts` is only data. The engine cannot use a part yet
([SPEC.md](../../library/SPEC.md) section 16 is informative only). After this
ticket a netlist can instantiate every part of model kind `primitive`,
`subcircuit` and `behavioral`, and `[[tests]]` of the parts run as tests.
Motors, batteries, panels (011-017) need this.

## Requirements

- R1: CLI option `--library <dir>` (repeatable, later dirs merged by SPEC
  section 3). Instance card in a netlist:
  `X<name> <node>... <part_id> [<param>=<value>]... [+<feature>|-<feature>]...`.
  Nodes map to the pins in the order of `[[pins]]` in the part file. Values use
  SPICE number syntax (`10u`, `4.7k`, `1meg`).
- R2: Instance parameters: defaults from the part, overrides from the card,
  expressions in the model evaluated with them. Override outside `min`/`max`
  is E0202. Override of a parameter with `adjustable = false` is E0050.
- R3: Features: enabled = part defaults + `+feature` - `-feature` + everything
  they `require`. Elements, outputs and parameters of a disabled feature are
  removed; `when_disabled = "short"` replaces a two-terminal element by a
  connection.
- R4: Model kinds `primitive`, `subcircuit`, `behavioral` are flattened into
  the circuit. Hierarchical names: elements `X1.R2`, internal nodes `X1.n1`,
  `0` stays global ground. Parts inside parts are expanded recursively.
- R5: `[[model.signals]]` and `[[model.outputs]]` work, including `tau`
  low-pass. Every signal is a result column named `s(<instance>.<signal>)`,
  appended after the current columns of the CSV. Currents of elements inside an
  instance are columns `i(<instance>.<element>)` (assumed, same style as
  today's `i(L1)`).
- R6: New command `lohuwika library-test <dir> [--part <id>]`: runs every
  `[[tests]]` entry of every part (or one part). Each test is turned into a
  netlist (stimulus, `tests.elements`, analysis `op`, `dc`, `tran`) and every
  `[[tests.expect]]` is checked (`value` with `abs_tol`/`rel_tol` and optional
  `at`, `min`/`max`, `file`+`column`). Output line per test:
  `PASS <part> <test>` or the E0206 line. Exit 0 when all pass, 1 when one
  fails.
- R7: Cargo test `library_reference_tests` runs R6 over `library/` and fails
  with the E0206 lines. This is the CI path (no change to `.github/`).
- R8: All parts of `library/parts` with model kind `primitive`, `subcircuit`
  or `behavioral` pass their own reference tests, unchanged tolerances.
- R9: Parts of kind `load` and `noise_source` are not simulated here. They are
  listed by `library-test` as `SKIP <part> model kind '<kind>' needs LoHuWiKa#011`
  (never silent). Instantiating one gives E0208.

## Edge cases and errors

New codes, each with a `explain` text and a negative test. Text format
`<file>:<line>:<col>: error[E0xxx]: <text>` like existing diagnostics.

- E0200 `unknown part '<id>'`: id not in the loaded libraries.
- E0201 `unknown parameter '<p>' for part '<id>'`.
- E0202 `parameter '<p>' = <value> outside [<min>, <max>]`.
- E0203 `unknown feature '<f>' for part '<id>'`.
- E0204 `part '<id>' has <n> pins, instance gives <m> nodes`.
- E0205 `unknown model element type '<t>'`. Also: probe or element node that
  does not exist in the flattened model.
- E0206 `part <id> test <name> probe <probe>: got <x>, expected <y> +- <tol> (deviation <d>)`.
- E0207 `<dir>: no library.toml` or library fails validation (message of the
  validator code is kept).
- E0208 `part '<id>': model kind '<kind>' not supported yet (LoHuWiKa#011)`.
- Part test with a wrong expected value: the tolerance is never loosened. If a
  shipped part fails its own test, open a decision in `decisions/open/`.
- A part instance never changes the library files (read only).

## Affected areas

- `crates/lohuwika-core/src/`: new module for part expansion and test bench builder.
- `crates/lohuwika-spice/`: X-card with part id, `+feature`/`-feature`.
- `crates/lohuwika-cli/src/lib.rs`: `--library`, `library-test`, signal columns in `csv.rs`.
- `crates/lohuwika-libformat/`: read-only use; only add API if needed.
- `docs/` (explain texts for E0200-E0208), `CHANGELOG.md`, `docs/TASKS.md` row LIB-01.

## Out of scope

- Loads, state machines, noise (LoHuWiKa#011). Stimulus modes (LoHuWiKa#012).
- Sidecar file `<project>.lohuwika.toml` (INT-09).
- Changes to SPEC.md section 17 beyond the netlist card above; no format bump.
- Changing golden data or existing tests.

## Decisions and assumptions

- 2026-12-03: error codes E0200-E0229 reserved for this ticket (assumed, no
  E02xx exists yet; max in use is E0126).
- 2026-12-03: instance card syntax and column names `s(...)`, `i(inst.el)` (assumed).
- 2026-12-03: `library-test` lives in `lohuwika-cli`, not `lohuwika-libcheck`,
  because it needs the engine (assumed).

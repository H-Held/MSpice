# 100 - Summary

## Result

- `lohuwika robust <netlist> [--faults open,short,drift] [--drift <percent>]
  [--parts <list>] [--json <file>] [--threads <n>]` (R1). Default faults
  `open,short`, drift 20 %.
- Fault helper `lohuwika-spice::fault` (`faults`, `apply`, `default_parts`,
  `find_part`): variants built on a copy of the flat netlist (R2).
- Baseline first; E1311 when it fails a check; E1310 without `.check` (R3).
- Table `part | fault | result`, criticality per part, summary
  `robust: <n> faults, <k> break at least one check`, JSON per
  `docs/api/robust.md` + `docs/api/robust.schema.json`; exit 0 (R4).
- Failed variant: `breaks: no convergence (<code>: <message>)`, run goes on (R5).
- Parallel variants, fixed order; JSON byte-identical for any `--threads` (R6).
- Errors E1310 to E1315. Help text, README, `crates/README.md`, CHANGELOG (Y).
- Last complete PROGRESS.md: `b35e3f0`.

## Tests

- `cargo test --release -p lohuwika-cli --test robust`: 20 passed (C1 to C14
  plus extra positive and negative cases).
- `cargo test --release -p lohuwika-spice --lib fault`: 10 passed; doc test ok.
- `cargo test --workspace --release --locked` (all time classes, before the
  dev merge): 983 passed, 0 failed.
- `cargo fmt --all --check` ok; clippy Rust 1.100 Docker `-D warnings`: 0.

## Test changes

None.

## Decisions

- 2026-12-11: independent V and I sources are not default parts (test bench:
  supply, stimulus); named with `--parts` they get every chosen fault. Reason:
  eval C1/C2 count 4 faults for the divider with V1.
- 2026-12-11: two-pin open/short replace the part by 1 TΩ / 1 mΩ, name kept
  (`i(<part>)` still resolves). Rejected: 1 mΩ in parallel (a shorted supply
  would keep its voltage).
- 2026-12-11: multi-pin open = pin moved to a new net joined by 1 TΩ; short =
  1 mΩ per pin pair; pairs on one net skipped (no-op). MOSFET: pins d, g, s;
  bulk follows source (importer needs bulk = source).
- 2026-12-11: drift on V/I scales DC value, pulse v1 v2, sin vo va, PWL
  values; not times, not AC. Order: +d then -d.
- 2026-12-11: every failed variant (import or simulation) is "no convergence"
  with its code: E1013 for a simulation failure, else the import code.
- 2026-12-11: no threads error existed (008 open): new E1314 `--threads must
  be a whole number of at least 1`; unknown fault kind E1315. E1316-E1319 free.
- 2026-12-11: baseline simulation failure: `error E1013: baseline run:
  simulation failed: ...`, exit 1 (not specified in the ticket).
- 2026-12-11: eval C9 "short makes a node floating" cannot happen with
  1 mΩ / 1 TΩ; test uses `B1 V=sqrt(6-v(x))`: R1 short and R2 open give NaN
  (E1013). Same requirement R5, other circuit.
- 2026-12-11: JSON without times; keys alphabetical (serde_json default).
- 2026-12-11: E1312 to E1315 are usage errors with the existing prefix
  `lohuwika: error Exxxx:` and help hint; E1310/E1311 use `<netlist>: error`.

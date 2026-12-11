# 100 - Progress

Updated: 2026-12-11 14:30 UTC

## State

Code, tests and docs complete; all eval checks C1 to C14 pass locally. Branch
not pushed yet: the push of the agent session was refused by its permission
system (not by Git). Merge waits for the push and a green branch CI.

Done:

- `mspice-spice::fault`: fault list (`faults`), variant copy (`apply`),
  `default_parts`, `find_part`; unit tests and doc test.
- `mspice robust` in `crates/mspice-cli/src/robust_cmd.rs`: options, baseline,
  parallel variants, table, criticality, summary, `--json`.
- `docs/api/robust.md`, `docs/api/robust.schema.json`, help text, README,
  `crates/README.md`, CHANGELOG (Y).
- Tests `crates/mspice-cli/tests/robust.rs` (eval C1 to C14 plus extra
  positive and negative cases).

## Next step

Push branch, watch CI, then SUMMARY.md and merge into `dev` as in
docs/WORKFLOW.md.

## Decisions and assumptions

- 2026-12-11: Independent V and I sources are not default parts (test bench:
  supply, stimulus). Named with `--parts` they get every chosen fault. Reason:
  eval C1 and C2 count 4 faults for the divider with V1; a shorted ideal
  supply says nothing about the circuit.
- 2026-12-11: Two-pin open/short replace the part by 1 TΩ / 1 mΩ (the part
  keeps its name, so `i(<part>)` still resolves). Multi-pin: open = pin moved
  to a new net joined by 1 TΩ; short = 1 mΩ added per pin pair. Pin pairs on
  the same net are skipped (no-op variant). MOSFET: pins d, g, s; bulk
  follows the source (importer requires bulk = source).
- 2026-12-11: Drift on V/I sources scales DC value, pulse v1 v2, sin vo va,
  PWL values; not times, not AC. Two variants per part: +d then -d.
- 2026-12-11: Every failed variant (import or simulation error) is
  "breaks: no convergence" with its code: E1013 for a simulation failure,
  else the import code as in report.md.
- 2026-12-11: No threads error code existed (008 not done): new E1314
  `--threads must be a whole number of at least 1`. Unknown fault kind: E1315.
  E1316 to E1319 stay free.
- 2026-12-11: Eval C6 baseline with a simulation failure (not a failed
  check): `error E1013: baseline run: simulation failed: ...`, exit 1.
- 2026-12-11: Eval C9 "short makes a node floating": with 1 mΩ / 1 TΩ no net
  floats, so the test uses `B1 V=sqrt(6-v(x))`: R1 short and R2 open give NaN
  in the matrix (E1013). Same requirement R5, other circuit.
- 2026-12-11: JSON without times (C10 byte-identical); keys alphabetical
  (serde_json default).

## Rejected approaches

- Short of a two-pin part as 1 mΩ in parallel: a shorted supply would still
  hold its voltage; replacing models the failed part.
- Text-level netlist rewrite: variants built on the flat netlist instead
  (subcircuit parts included, no re-parsing).

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release -p mspice-cli --test robust` | `test result: ok. 20 passed; 0 failed` |
| `cargo test --release -p mspice-spice --lib fault` | 10 passed |
| `cargo test --workspace --release --locked` (all time classes) | 983 passed, 0 failed |
| `cargo fmt --all --check` | ok |
| clippy, Rust 1.100 in Docker, `-D warnings` | `CLIPPY 0` |

## Test changes

None.

## Open problems

- Branch push refused by the agent's permission system; needs Dennis.

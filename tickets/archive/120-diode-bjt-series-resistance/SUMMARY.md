# 120 - Summary

## Result

- `crates/lohuwika-spice/src/import/elements.rs`: diode `.model` accepts `rs`,
  BJT `.model` accepts `rb`, `re`, `rc` (ohm, default 0) (R1, R2). A value
  above 0 adds a resistor from the terminal net to an internal node
  `<element>#internal` (diode, anode side as ngspice) or
  `<element>#collector`, `#base`, `#emitter` (BJT); junctions, charges and
  the breakdown current sit behind it. `0` adds nothing: bit-identical result
  and node list (C2). Netlist nets are registered first, internal nodes after
  them.
- Negative, NaN or infinite value: `<element>: model parameter '<p>' of model
  '<m>' must be finite and not negative`, exit 1 (R4, C4). A netlist net
  named like an internal node: `<element>: net '<name>' is reserved for the
  internal node of the series resistance`.
- `.op` and `--fixed-step` use the same circuit, so the same models (edge
  case); `.op` checked by a test.
- `crates/README.md`: supported model parameters and internal node names.
- No change in `lohuwika-core`: the importer builds the resistors with
  `Circuit::resistor`, `describe` shows them as `R` parts.

## Tests

- New `crates/lohuwika-spice/tests/series_resistance.rs` with netlists and
  ngspice references in `tests/data/series/` (`gen_ngspice.sh`):
  - C1: diode `rs = 0.05`, 1 mA to 3 A forward and the same current through
    a second diode in breakdown (`bv`) and its `rs`: largest deviation 0.06 %.
  - C3: NPN and mirrored PNP, `rb = 10`, `re = 0.5`, `rc = 1`, base current
    1 mA, collector 0 to 2 V; collector current 0.13 %, base voltage 0.06 %.
  - Each resistance removed in turn: the comparison fails (sensitivity).
  - C2, internal node names, `.op`, C4 (all four parameters), C5 (`xyz`,
    `rbm` still rejected), reserved net name.
- `lohuwika-cli` `tests/cli.rs`: new `series_resistance_of_models_through_the_cli`
  (exit 1 with the exact text, CSV header with `v(d1#internal)`).
- Full workspace tests, fmt, Docker clippy pass.

## Test changes

- TC-120-1: `inline_netlists_report_their_errors` used `rs=2` as the
  unsupported diode parameter; now `kf=2`, same text pattern and exit code.

## Decisions

- 2026-12-11: reference is ngspice 47 (installed here), not 45; the diode,
  BJT and DC sweep code for these models did not change between them.
- 2026-12-11: references are ngspice `.dc` sweeps with `reltol=1e-7
  vntol=1e-12 abstol=1e-15`. With the default `reltol=1e-3` ngspice stops up
  to 0.3 V off the breakdown curve (40.27 V at `ibv`, where 40 V is right)
  and is no usable reference. LoHuWiKa runs with its defaults.
- 2026-12-11: the 0.5 % of R3 is relative to the reference value where that
  is at least 1 % of the column's largest value, else relative to the largest
  value: the collector current crosses zero near `vce = 0`, where a relative
  limit has no meaning.
- 2026-12-11: comparison by a slow transient ramp (C1 says so) without
  junction charges, so every sample is a DC point; charges behind the
  internal node follow ngspice's topology and are not compared separately.
- 2026-12-11: internal nodes stay visible as CSV columns and in `.op`
  (ngspice hides them unless saved). They exist only when a resistance is
  set, which was an error before, so no existing output changes; hiding them
  would need a node flag in `lohuwika-core` for little gain.
- 2026-12-11: a net named like an internal node is an error instead of
  silently joining the two nets.

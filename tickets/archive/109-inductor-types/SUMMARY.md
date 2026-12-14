# 109 - Summary

Last complete PROGRESS.md: commit `72aea00`.

## Result

- Library: optional `[inductor]` table (SPEC 13.4, schema, unit `m^2`,
  `PartInfo::inductor`): `construction` (10 types, E0007), `l_vs_current`
  (E1370), `coupling` (E1371), bead `z_vs_frequency`, `z_vs_current`,
  `z_reference_frequency`, PCB spiral geometry (E1372, `modified_wheeler`),
  stray-field keys for LoHuWiKa#110 (`stray_dipole`, `stray_axis`,
  `gap_position`, `gap_width_mm` (negative: E0033), `winding_return`,
  `ground_plane_distance`). Keys of other constructions E0004, missing E0005
  (R1, R5, R6).
- Engine: `magnetics::InductorCurve`, `Circuit::saturable_inductor` (L(I) in
  transient, notice once above the table in `SimResult::notices`) (R2);
  `Circuit::coupled_inductors` with `Winding` (R3); `magnetics::FerriteBead`
  (Z(f) times DC-bias derating, notice once above the table) (R4).
- 10 generic parts in `library/parts/`, `docs/parts/inductors.md` (R7).

## Tests

- `cargo test --workspace --release` (all time classes): 83 binaries ok,
  981 passed, 4 ignored, 0 failed (before the merge of `dev`).
- Checks C1-C14: `crates/lohuwika-core/tests/inductor_types.rs`,
  `crates/lohuwika-cli/tests/inductor_docs.rs`, `public_api.rs`, libcheck
  fixtures `library/tests/invalid/E0007_inductor_construction`,
  `E0033_inductor_gap_width`, `E1370_*`, `E1371_*`, `E1372_*`,
  `valid/inductor_stray_field`.
- `cargo fmt --all --check` ok; clippy Rust 1.100 Docker `-D warnings`: 0.

## Test changes

- TC-109-1: code count 58 -> 61 in `code_table_is_sorted_and_complete`,
  `every_code_has_negative_test`, `codes_text_lists_all_codes`,
  `codes_json_lists_all_codes` (new codes E1370-E1372, reserved in the
  ticket). Proof: 58 fails on the new table; a new code without fixture still
  fails `every_code_has_negative_test`.

## Decisions

- 2026-12-11: `l_vs_current` = incremental inductance dPhi/dI (datasheet
  curves); engine integrates it to the flux. Secant reading lets the flux fall
  for steep tables (unstable).
- 2026-12-11: engine API only; library parts reach the engine with
  LoHuWiKa#010. SPICE `K` stays unsupported (out of scope).
- 2026-12-11: engine errors carry the ticket text
  (`error E1370: <name>: ...`, `error E1371: ...`).
- 2026-12-11: bead `Z(f, I) = Z_f(f) * Z_I(I) / Z_I(0)`, Z_f log-log,
  Z_I linear.
- 2026-12-11: "invalid-field code" = E0033 for `gap_width_mm = -1`, E0007
  for a wrong `construction`.
- 2026-12-11: dev-dependency `lohuwika-core` -> `lohuwika-libformat` (workspace
  crate, no new package) for tests with library parts.
- 2026-12-11: C5 at equal self-L: ideal ratio 0.625 at D = 0.5 (minimum over
  D); simulated about 0.62, at the band edge. Test also checks 0.625 +-2 %.
  Open: `decisions/closed/2026-12-11-109-coupled-ripple-ratio.md`.
- 2026-12-11: video time stamps not available (fetched page title did not
  match the topic); docs page marks them open, nothing invented.

## Open points

- Answer to the C5 decision file.
- Time stamps of the source video in `docs/parts/inductors.md`.
- Couplings not in the netlist JSON export (`describe`).

## Version impact

Y.

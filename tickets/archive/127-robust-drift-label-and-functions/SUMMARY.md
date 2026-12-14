# 127 - Summary

## Result

- R1: drift label (table and JSON `detail`) shows the percentage as given:
  `--drift 7` gives `+7%`/`-7%`, `5.5` gives `5.5%` (`fault.rs` `percent`
  rounds `d * 100` to 12 significant digits).
- R2: drift of an interference source scales only its level: `mains` `rms`,
  `eft`/`surge`/`esd`/`rfam` `level`, `wifi` `amp`, `telegraph` `low` and
  `high`. A level left out with a non-zero default gets the scaled default
  (`mains` 230 V, `wifi` 1, `telegraph` `high` 1). Lists (`harm`, `dips`),
  frequencies, times, seeds stay. `docs/api/robust.md` updated.

## Tests

- `lohuwika-spice` unit tests: `drift_label_shows_the_percentage_as_given`,
  `drift_of_mains_scales_only_rms`, `drift_keeps_harmonic_orders` (negative
  of the old token-wise scaling), `drift_of_interference_functions_scales_their_levels`.
- `lohuwika-cli` `tests/robust.rs`: `drift_label_shows_the_percentage_as_given`
  (table and JSON), `drift_of_mains_with_harmonics_scales_the_rms` (both
  variants run, rms ratio 1.2 and 0.8 within 1e-6).
- `cargo test --release -p lohuwika-spice --lib fault`: 14 passed;
  `-p lohuwika-cli --test robust`: 22 passed.
- Full run after merging `dev` (a16e7fe):
  `cargo test --workspace --release --locked --no-fail-fast`: 1187 passed,
  0 failed, 8 ignored.
- `cargo fmt --all --check` ok; clippy 1.100 (Docker) `-D warnings`: 0.

## Decisions

- 2026-12-11: label by rounding instead of passing the percent text into
  `fault::faults`: no change of its signature (fraction), no change of the
  existing unit tests. 12 digits keep every input up to 12 significant digits.
- 2026-12-11: `telegraph` `low` and `high` count as its level (both are
  voltages of the source); otherwise drift of a telegraph source would do
  nothing.
- 2026-12-11: level table in `fault.rs` (not shared with the importer) to keep
  this ticket out of `import/interference.rs` (129 changes that file).

## Test changes

- none.

## Version impact

- Z.

# 036 - Progress

Updated: 2026-12-09

## State

Code, tests and docs done; all tests pass locally (Linux, release). Next:
CI on the ticket branch (Windows), then SUMMARY and merge.

Done:

- `crates/mspice-layout/src/dc/`: `raster.rs` (grid per copper layer,
  tracks with arcs, pads with rotation, zone fills, areas), `solver.rs`
  (conjugate gradients, Jacobi preconditioner, product from voltage
  differences), `mod.rs` (`grid`, `solve`, `via_resistance`, results, loss
  file, PNG). `src/png.rs`: own PNG writer (stored zlib, no new crate).
- Config `[dc]`, `[[dc_source]]`, `[[dc_sink]]`, `[[dc_element]]`
  (`config.rs`); `board.rs` reads zone `filled_polygon`.
- CLI `mspice layout dc`, `--loss-out`, `--png` (E0706 with exit 2 for
  another tool).
- Fixtures `strip`, `fan_sym`, `fan_asym` (`make_fixtures.py`).
- Docs: `docs/api/layout.md` (tool `dc`, config, results, files, E0900 to
  E0904), CHANGELOG, `crates/README.md`, ARCHITECTURE.

## Decisions and assumptions

- 2026-12-09: JSON in mV, mW, A, A/mm² (keys `voltage_mv`, `loss_mw`,
  `copper_loss_mw`), not V and W as in R3: the JSON of 032 writes every
  number with 4 decimals, so 4.794 mV would be `0.0048` V. The API
  (`dc::Solution`) holds V and W.
- 2026-12-09: no `[[dc_sink]]` in the config gives E0900 for the first
  source (eval C8 "sink removed"). No `[[dc_source]]`: E0903.
- 2026-12-09: new code E0903 (setup errors: port touches no copper, two
  ports on the same copper, no copper layer, wrong size of the temperature
  field) and E0904 (cannot write `--loss-out` or `--png`). Range E0900 to
  E0999 is ours (rd, 2026-12-08).
- 2026-12-09: own CG solver, not the sparse LU of `mspice-core`: the grid
  has up to 50·10⁶ unknowns; LU fill-in would not fit. `mspice-layout`
  stays without dependency on `mspice-core`.
- 2026-12-09: solver aims at relative residual 10⁻¹³; accepts 10⁻¹⁰ when
  round-off stops it (a 1 Ω sink next to mΩ copper). The matrix product
  works on voltage differences, so a large common voltage loses no digits.
- 2026-12-09: copper without a path to a sink is not solved (no voltage);
  a source there is E0900.
- Areas (`layer`, `from`, `to`) as hole or screw input (R2 "hole or area").

## Rejected approaches

- Product `A x` from the full matrix: with a sink tied to 1 V through 1 Ω,
  the residual stopped at 4·10⁻¹⁰ (round-off of x near 1 V); the difference
  form reaches 10⁻¹³.

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | 794 passed, 4 ignored |
| `cargo test -p mspice-layout --test dc` (3 runs) | 18 passed each |
| `cargo fmt --all --check`; clippy (Rust 1.100) Linux and `--target x86_64-pc-windows-gnu` | pass |
| `cargo deny check` | ok |

Eval: C1 4.7939 mΩ (expected 4.794; also at `grid_mm` 0.5); C2 manual:
thickness taken out of σ·t, C1 test fails (and test `c2_copper_thickness_is_used`
with 70 µm); C3 conservation < 10⁻⁹ on all fixtures; C4 2.5 A each within
0.1 %; C5 branch 1 6.35 A, 2 and 4 1.46 A, 3 0.73 A; C6 factor 1.393;
C7 identical JSON; C8 E0900 (no sink, and sink on another net); C9 E0901.

C4 runtime (`mspice layout dc fan_sym --json`, release, median of 5):
235 ms.

## Test changes

- TC-036-1: `unknown_tool_is_an_error` expects `(tools: info, dc)`.

## Open questions

None.

## Next step

Push, CI green on Windows and Linux, SUMMARY, merge.

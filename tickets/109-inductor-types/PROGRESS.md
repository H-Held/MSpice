# 109 - Progress

Updated: 2026-12-11 17:00 UTC

## State

All requirements implemented locally; tests of the touched crates pass. Push to
the ticket branch was refused by the session's permission system (not by Git);
work is committed locally only. Not merged.

Done:

- R1, R5: `[inductor]` in `mspice-libformat` (`part/inductor.rs`), SPEC 13.4,
  schema, unit `m^2`, `PartInfo::inductor`.
- E1370, E1371, E1372: code table, `library/docs/errors/`, ERRORS.md,
  fixtures in `library/tests/invalid/`; valid fixture `inductor_stray_field`.
- R2: `magnetics::InductorCurve`, `Circuit::saturable_inductor`: flux
  formulation in the trapezoid and BDF2 stamps, `SimResult::notices`.
- R3: `Circuit::coupled_inductors` with `Winding`; mutual stamps per coupling.
- R4: `magnetics::FerriteBead` (log-log Z(f) times derating ratio).
- R6: `part::modified_wheeler`, `SpiralGeometry::inductance`.
- R7: 10 generic parts in `library/parts/`, `docs/parts/inductors.md`.
- Tests: `crates/mspice-core/tests/inductor_types.rs` (C1, C3 to C9, C14),
  `crates/mspice-cli/tests/inductor_docs.rs` (C10, C13), public_api (C11, C12),
  fixtures (C2, C4, C6, C12, C14 through libcheck).

## Next step

Push branch (needs permission), then branch CI, SUMMARY.md, merge into `dev`.

## Decisions and assumptions

- 2026-12-11: `l_vs_current` = incremental inductance dPhi/dI (what datasheet
  curves show); engine integrates it to the flux. Secant reading would let the
  flux fall for steep tables (unstable).
- 2026-12-11: engine API only (`saturable_inductor`, `coupled_inductors`,
  `FerriteBead`); library parts reach the engine with MSpice#010. SPICE `K`
  stays unsupported (out of scope).
- 2026-12-11: engine errors carry the ticket text, e.g.
  `error E1370: <name>: l_vs_current must not rise with current`.
- 2026-12-11: bead `Z(f, I) = Z_f(f) * Z_I(I) / Z_I(0)`; Z_f log-log, Z_I linear.
- 2026-12-11: negative `gap_width_mm` is E0033 ("invalid-field code"),
  bad `construction` E0007; keys of other constructions E0004, missing E0005.
- 2026-12-11: C5 at equal self-L: ideal ratio 0.625 at D = 0.5 (minimum over
  D); simulated 0.62 inside the band edge. Question in
  `decisions/open/2026-12-11-109-coupled-ripple-ratio.md`.
- 2026-12-11: video time stamps not available (fetched page title did not
  match the topic); docs page marks them open instead of inventing them.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release -p mspice-core --test inductor_types` | ok. 13 passed |
| `cargo test --release -p mspice-core --doc` | ok. 26 passed |
| `cargo test --release -p mspice-libformat -p mspice-libcheck` | all ok (116 + 99 + 38 + ... ) |
| `cargo fmt --all --check` | ok |
| clippy Rust 1.100 in Docker, `-D warnings` | `CLIPPY 0` (after `116a989`) |
| `cargo test --workspace --release` (all time classes) | 83 test binaries ok, 981 passed, 4 ignored, 0 failed |

## Test changes

TC-109-1: code count 58 -> 61 in 4 tests (new codes E1370 to E1372).

## Open problems

- Push refused in this session; branch only local.
- Coupling not in the netlist JSON export (`describe`).

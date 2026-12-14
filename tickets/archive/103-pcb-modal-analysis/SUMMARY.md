# 103 - Summary

## Result

- `lohuwika mech modal <board> [--modes n] [--config f] [--json f] [--png-dir d]`
  (R1): eigenfrequencies, effective mass share out of plane, place of the
  largest deflection, one PNG per mode, JSON per `docs/api/mech.md` and
  `docs/api/mech.schema.json` (R5).
- Module `crates/lohuwika-layout/src/mech/` (`outline`, `config`, `plate`,
  `eigen`, `mod`); CLI `crates/lohuwika-cli/src/mech_cmd.rs`. No new dependency.
- Plate (R2): Mindlin with MITC4 shear plus plane-stress membrane part on a
  grid over the `Edge.Cuts` outline; cutouts and drills removed. Supports (R3):
  mounting holes `fixed`, `pinned` (default), `free`, edge clamps. Masses (R4):
  `[[mass]]` or footprint property `mass_g`, spread over the courtyard.
- Validation (R6, R7): simply supported 100 x 80 x 1.6 mm FR-4, Navier
  639.86 / 1389.3 / 1810.6 Hz; 2.5 mm mesh 639.81 / 1389.19 / 1812.56 Hz;
  1.25 mm mesh 639.36 / 1386.71 / 1806.96 Hz (limit about 639.2 Hz = Mindlin
  correction -0.1 %). Halving the element size: first frequency -0.07 %.
  Free-free: 6 modes <= 0.004 Hz, then 463 Hz; mass shares add up to 1.
- Errors E1330 to E1336; codes E1334 to E1336 new from the reserved range.
- Version impact: Y (new command).

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (Linux) | all suites ok: 991 passed, 0 failed, 4 ignored |
| `cargo test --release -p lohuwika-layout --test mech` | 17 passed, 0 failed |
| `cargo test --release -p lohuwika-cli --test mech_cli` | 10 passed, 0 failed |
| `cargo fmt --all --check` | ok |
| clippy 1.100 in Docker, `-D warnings` | `CLIPPY 0` |

Time class: `c4` (2.5 and 1.25 mm meshes) about 4.8 s CPU, release, one
thread, median of 3: module `speed_medium`. All others below 2 s CPU (`c3`
about 2.0 s with 10 modes, so it asks for 7 modes now). Wall times on the
test machine were higher (load average about 50 from parallel agents).

## Test changes

None.

## Decisions

- 2026-12-11: own crate code, no new dependency. Banded Cholesky plus subspace
  iteration: simple, deterministic, fast enough for 2.5 mm elements (about
  4000 DOF, 1 s CPU).
- 2026-12-11: plate = Mindlin with MITC4 shear (shear-deformable as R2 asks,
  no locking at h/L = 0.016) plus plane-stress membrane part. Reason: the
  ticket wants 6 rigid body modes free-free; a pure bending plate has only 3.
  Flat symmetric plate: no coupling, so both parts are solved apart.
- 2026-12-11: structured grid over the outline box, cell in when its centre is
  inside. Rectangles exact; curved edges stepped at the element size.
- 2026-12-11: library parts have no `mass_g` field and no link from footprint
  to library part. The mass comes from the footprint property `mass_g` (a
  schematic field reaches the board as footprint property) or `[[mass]]`.
  Same result, other way (small deviation).
- 2026-12-11: config file `lohuwika-mech.toml` next to the board by default,
  own format: `lohuwika-layout.toml` rejects unknown keys, so `[mech]` there
  would break `lohuwika layout`.
- 2026-12-11: notices and `no mass for:` go to standard error and into the
  JSON `notices`; standard output holds the table.
- 2026-12-11: new codes E1334 (config), E1335 (mesh), E1336 (solver) from the
  reserved range. E1330 also for a board without any `Edge.Cuts` shape:
  `board has no outline on Edge.Cuts` (no point to name).
- 2026-12-11: subspace iteration orthonormalises with Gram-Schmidt (twice),
  not with a Cholesky of the projected mass: free-free rigid modes made it
  singular in the first run.
- 2026-12-11: pinned edge clamps along x or y also hold the rotation along the
  edge ("hard" simple support). Reason: with deflection only ("soft") the
  Mindlin plate got a boundary layer and converged to 634 Hz, 0.9 % below
  Navier; hard support converges to 639.2 Hz (theory: -0.1 %).
- 2026-12-11: C14 read-only folder: one test with a directory where the image
  should go (fails for every user and system), one unix test with mode 0555
  (needs a non-root user, as on CI).

## Open points

- Curved outlines are stepped at the element size; slanted pinned edges hold
  deflection only (soft support). Documented in `docs/api/mech.md`.
- Last complete `PROGRESS.md`: commit `a5ba28e`.

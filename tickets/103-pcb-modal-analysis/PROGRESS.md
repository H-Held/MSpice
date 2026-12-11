# 103 - Progress

Updated: 2026-12-11 15:30 UTC

## State

Code written: module `mech` in `crates/mspice-layout/src/mech/` (`outline`,
`config`, `plate`, `eigen`, `mod`), CLI `crates/mspice-cli/src/mech_cmd.rs`,
docs `docs/api/mech.md` and `mech.schema.json`, tests
`crates/mspice-layout/tests/mech.rs` and `crates/mspice-cli/tests/mech_cli.rs`,
CHANGELOG entry. Simply supported 100 x 80 x 1.6 mm (Navier 639.86 /
1389.3 / 1810.6 Hz): 2.5 mm mesh 639.81 / 1389.19 / 1812.56 Hz, 1.25 mm mesh
639.36 / 1386.71 / 1806.96 Hz. Limit about 639.2 Hz = Mindlin shear and rotary
inertia correction of -0.1 % (expected for h/L = 0.016).

## Next step

Merge into `dev` (SUMMARY, archive, board, index).

## Decisions and assumptions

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
- 2026-12-11: config file `mspice-mech.toml` next to the board by default,
  own format: `mspice-layout.toml` rejects unknown keys, so `[mech]` there
  would break `mspice layout`.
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

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (Linux) | all suites ok: 991 passed, 0 failed, 4 ignored |
| `cargo test --release -p mspice-layout --test mech` | 17 passed, 0 failed |
| `cargo test --release -p mspice-cli --test mech_cli` | 10 passed, 0 failed |
| `cargo fmt --all --check` | ok |
| clippy 1.100 in Docker, `-D warnings` | `CLIPPY 0` |

Time class: `c4` (2.5 and 1.25 mm meshes) about 4.8 s CPU, release, one
thread, median of 3: module `speed_medium`. All others below 2 s CPU (`c3`
about 2.0 s with 10 modes, so it asks for 7 modes now). Wall times on the
test machine were higher (load average about 50 from parallel agents).

## Test changes

None.

## Open problems

None.

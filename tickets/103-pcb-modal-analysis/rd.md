# 103 - PCB eigenfrequencies (modal analysis) with component masses

- Status: in-progress
- Difficulty: expert (plate finite elements, eigenvalue solver, validation against analytic solutions)
- Task: none
- Requested by: Henry
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/103-pcb-modal-analysis
- Merge into: dev
- Needs: none (032 layout core done)
- Related: 040 (static bending; should reuse the plate model of this ticket), 037 (thermal), 049 (mesh code may be shared)
- Decision: none
- Version impact: Y

## Goal

Henry wants to see at which frequencies a board resonates (fans, motors,
transport vibration) and how heavy parts and mounting holes shift them.

## Requirements

- R1: `mspice mech modal <board.kicad_pcb> [--modes <n>] [--config <toml>] [--json <file>] [--png-dir <dir>]`.
  Default 6 modes.
- R2: Plate model: board outline and cutouts from Edge.Cuts, thickness from
  the board stack-up, material from config `[mech]` (default FR-4: E 22 GPa,
  ν 0.15, ρ 1900 kg/m³, assumed), shear-deformable plate elements.
- R3: Supports: mounting holes (footprints with `MountingHole` in the
  library id or config list) as `fixed`, `pinned` (default) or `free`;
  config per hole. Edge clamps from config (outline segment ranges).
- R4: Component masses: from the library part `mass_g` or config
  `[[mass]] ref, mass_g`, placed at the footprint centre, spread over the
  courtyard. Parts without a mass: list `no mass for: ...`.
- R5: Output: frequency per mode in Hz, effective mass share, max
  deflection location; PNG per mode (normalised mode shape colour map over
  the board). JSON per `docs/api/mech.md`.
- R6: Validation tests: simply supported rectangle 100 × 80 × 1.6 mm FR-4,
  first 3 modes within 2 % of the analytic Navier solution
  f_mn = (π/2)·(m²/a² + n²/b²)·√(D/(ρh)), D = E h³ / (12 (1 − ν²)).
  Free-free plate: 6 rigid modes ≤ 1 Hz before the first elastic mode.
- R7: Mesh refinement study in the tests: halving the element size changes
  the first frequency by less than 1 %.

## Edge cases and errors

- Board without a closed Edge.Cuts outline: exit 1, `error E1330: board outline is not closed at (<x>, <y>) mm`.
- No supports at all: notice `notice: no supports; free-free modes (first 6 are rigid body)`.
- `--modes` ≤ 0 or > 100: exit 2, `error E1331: --modes must be 1..100`.
- Mounting hole named in config but not on the board: exit 1, `error E1332: mounting hole '<ref>' not found`.
- Mass larger than the board mass ×100: notice only.
- Output file cannot be written: exit 1, `error E1333: cannot write '<file>': <os reason>`, no JSON written.

## Affected areas

- New module `mech` in `crates/mspice-layout` or a new crate; `crates/mspice-cli`; `docs/api/mech.md`; `CHANGELOG.md`.

## Out of scope

- Static bending from screws (040). Forced vibration response and fatigue.

## Decisions and assumptions

- 2026-12-11: Henry asked for eigenfrequency and bending; bending stays 040, which reuses this plate model.
- 2026-12-11: FR-4 defaults E 22 GPa, ν 0.15, ρ 1900 kg/m³ (assumed, typical datasheet range).
- 2026-12-11: E1330 to E1339 reserved (assumed).

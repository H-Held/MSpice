# 109 - Inductor types in the library: toroid, gapped ferrite, coupled, thin-film, ferrite bead, PCB spiral, pot core

- Status: in-progress
- Difficulty: hard (saturation and DC-bias curves, coupled windings, stray-field parameters for 110)
- Task: none
- Requested by: Henry
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/109-inductor-types
- Merge into: dev
- Needs: none
- Related: 110 (magnetic coupling check uses the stray-field data), 078 (Laplace sources), 010 (library parts in the engine)
- Decision: none
- Version impact: Y

## Goal

Henry collected how inductor types differ (video notes, source
`https://www.youtube.com/watch?v=RnZk9kaUJ9w` and part 1). MSpice shall model
these differences, so a design can compare types by ripple, saturation,
losses and stray field.

## Requirements

- R1: Library field `construction` for inductors: `drum_unshielded`,
  `drum_shielded`, `toroid`, `gapped_ferrite`, `pot_core`, `coupled`,
  `thin_film_chip`, `multilayer_chip`, `ferrite_bead`, `pcb_spiral`.
- R2: Saturation: `l_vs_current` table (current, inductance) per part; engine
  uses L(I) in transient. Gapped ferrite falls slowly, ungapped ferrite falls
  sharply after its limit; tests show both shapes.
- R3: Coupled inductor `generic_inductor_coupled`: two windings, L1, L2,
  coupling k (sign by dot convention). Test: two-phase buck with k = −0.6
  (inverse coupling) has lower phase ripple than two single inductors of the
  same L (Henry's note: about 2 A to about 1 A).
- R4: Ferrite bead: impedance vs frequency table and DC-bias derating table
  (impedance at current); engine uses the derated impedance for the DC
  operating current. Test with the example of the notes: 105 Ω at 0 A, 15 Ω
  at 1 A, 4 Ω at rated current, ±10 %.
- R5: Stray-field parameters for 110 (no engine effect here): `stray_dipole`
  (A·m² per A, assumed axis), `gap_position` (`center_leg`, `outer_leg`,
  `none`), `gap_width_mm`, `winding_return` for toroids (`top`, `outside`).
- R6: PCB spiral: inductance from geometry (turns, inner/outer diameter,
  trace width) with a modified Wheeler formula; ground plane below lowers
  coupling (parameter for 110).
- R7: Generic example parts for each construction with reference tests;
  docs page `docs/parts/inductors.md` with the type comparison table (own
  words, values cited from the source with time stamp).

## Edge cases and errors

- `l_vs_current` not monotonic falling: libcheck error `error E1370: <part>: l_vs_current must not rise with current`.
- `coupled` with |k| ≥ 1: `error E1371: <part>: coupling k must satisfy |k| < 1`.
- Operating current above the last table point: inductance from the last point, notice once.
- PCB spiral with outer diameter ≤ inner: `error E1372: <part>: outer diameter must be larger than inner`.

## Affected areas

- `crates/mspice-libformat`, engine inductor model, `library/` generic inductors, `docs/parts/inductors.md`, `CHANGELOG.md`.

## Out of scope

- Field coupling into traces (110). Core loss models beyond a simple R(f) table.

## Decisions and assumptions

- 2026-12-11: Values from the video notes are used only as plausibility tests (±10 % to ±25 %), not as part data of real products.
- 2026-12-11: E1370 to E1379 reserved (assumed).

# 036 - PCB copper: DC current distribution and voltage drop

- Status: done
- Difficulty: expert (2D field solver on copper layers, meshing from board geometry, validation)
- Task: none
- Requested by: Henry
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/036-pcb-dc-current
- Merge into: dev
- Needs: LoHuWiKa#032: board reader in `lohuwika-layout` (tracks, zones, vias, layers)
- Related: LoHuWiKa#037, LoHuWiKa#039, INT-03
- Decision: none
- Version impact: Y

## Goal

Where does the current flow in the copper? Example: 200 A enter by a screw,
split over several fuses. Current divides inverse to resistance, so parts
near the screw get more. Base for heat (LoHuWiKa#037) and the fuse cascade test
(LoHuWiKa#039).

## Requirements

- R1: Solve `∇·(σ·t·∇V) = 0` per copper layer on a grid (finite volume,
  cell size `grid_mm`, default 0.25 mm). Copper σ = 5.96·10⁷ S/m at 20 °C,
  thickness from board stack, else 35 µm. Vias: resistors between layers,
  `R = ρ·h / (π·(r_o² − r_i²))`, plating 25 µm default.
- R2: Inputs in config `[[dc_source]]`: injection at pad, hole or area
  (current A, or voltage V), `[[dc_sink]]`: pad to a fixed voltage or through a
  resistor (Ω) to a node. Parts between two pads: `[[dc_element]]` with
  resistance (Ω). Pads are ideal conductors (equipotential).
- R3: Command `lohuwika layout dc <board> --config <file> [--png <out>]`.
  Output: current per source, sink and element (A), voltage per pad (V),
  max current density (A/mm²) with position, total loss (W), loss per cell
  as file for LoHuWiKa#037 (`--loss-out <file>`, binary f64 plus JSON header).
- R4: Hook for temperature: σ per cell from a temperature field,
  `ρ(T) = ρ20·(1 + 0.00393·(T − 20 °C))`. API function, used by 037.
- R5: Accuracy: straight strip L × W gives `R = ρ·L/(W·t)` within 1 % at
  `grid_mm` ≤ W/10. Current conservation: |Σ in − Σ out| < 10⁻⁹ · Σ in.
- R6: Symmetric board gives symmetric currents within 0.1 %.
- R7: Same input gives identical numbers (deterministic solver, fixed order).

## Edge cases and errors

- Source net not connected to any sink: `error E0900: no path from source '<s>' to any sink`, exit 1.
- Grid too large (> 50·10⁶ cells, assumed): `error E0901: grid has <n> cells; raise grid_mm`, exit 1.
- Solver not converged: `error E0902: solver did not converge (residual <r>)`, exit 1, no output files.

## Affected areas

- `crates/lohuwika-layout/` (module `dc`, solver), maybe `crates/lohuwika-core/src/sim/` sparse solver reuse (LoHuWiKa#006), `docs/api/layout.md`, `CHANGELOG.md`.

## Out of scope

- AC, skin effect, inductance. Heat (LoHuWiKa#037). Fuse models (LoHuWiKa#038).

## Decisions and assumptions

- 2026-12-08: Henry: test with screw input and several fuses needs real current distribution in copper.
- 2026-12-08: error range E0900 to E0999 for PCB physics (036 to 040).
- (assumed) 2D per layer is enough; copper thickness ≪ width.
- 2026-12-09: Henry confirmed: JSON in mV and mW (keys `voltage_mv`,
  `voltage_drop_mv`, `loss_mw`, `copper_loss_mw`) instead of V and W in R3,
  because the layout JSON writes 4 decimals; the API `dc::Solution` keeps V
  and W. Deviation from R3 accepted.
- 2026-12-09: Henry confirmed: E0900 also without `[[dc_sink]]`, E0903
  without `[[dc_source]]`; new codes E0903 (setup) and E0904 (write); own CG
  solver instead of the sparse LU of `lohuwika-core`.

# Ticket board

Last updated: 2026-12-09. Rules: [README.md](README.md). Only the state on `dev`
counts.

| # | Title | Status | Difficulty | Locked by | Target | Needs |
|---|---|---|---|---|---|---|
| 003 | [Find and add missing positive or negative tests](003-test-pairs/rd.md) | ready | medium | - | dev | none (002 done) |
| 008 | [Several CPU cores inside one simulation, automatic or chosen by the user](008-threads-in-one-run/rd.md) | ready | expert | - | dev | 006: own sparse LU on `dev` |
| 010 | [Engine instantiates library parts and runs their reference tests](010-library-parts-in-engine/rd.md) | ready | expert | - | dev | none |
| 011 | [Loads, state machines and noise sources in the engine](011-loads-state-machines-noise/rd.md) | blocked | expert | - | dev | 010 |
| 012 | [Stimulus modes for driving quantities and measurement files](012-stimulus-modes-measurements/rd.md) | blocked | hard | - | dev | 011 |
| 013 | [Fit unknown part parameters to measurements (`mspice fit`)](013-parameter-fit/rd.md) | blocked | expert | - | dev | 012 |
| 014 | [Motors: DC, AC (symmetric and asymmetric), stepper](014-motors-dc-ac-stepper/rd.md) | blocked | hard | - | dev | 011, 012 |
| 015 | [Servo, relay, lamps, LED, push button, potentiometer](015-servo-relay-lamp-controls/rd.md) | blocked | hard | - | dev | 011, 012 |
| 016 | [Sources and storage: lab supply, batteries, solar panel, wind turbine](016-sources-lab-battery-solar-wind/rd.md) | blocked | expert | - | dev | 011, 012 |
| 017 | [Motors as generators: DC, BLDC, e-scooter hub motor with regenerative braking](017-motor-generator-mode/rd.md) | blocked | expert | - | dev | 014, 016 |
| 018 | [Steady-state and recurring-pattern detection](018-steady-state-detection/rd.md) | ready | hard | - | dev | none |
| 019 | [Progress output `--progress=json` with pattern and cache info](019-progress-json-patterns/rd.md) | blocked | medium | - | dev | 018 |
| 020 | [MSpice version and API version for compatibility checks](020-version-api/rd.md) | ready | medium | - | dev | none |
| 021 | [mspice-kicad core: MCP server, KiCad connection, security, version check](021-kicad-mcp-core/rd.md) | blocked | expert | - | dev | 020 |
| 022 | [MCP tools: edit the PCB](022-mcp-pcb-edit/rd.md) | blocked | hard | - | dev | 021 |
| 023 | [MCP tools: images of schematic sheets and PCB areas](023-mcp-render/rd.md) | blocked | hard | - | dev | 021 |
| 024 | [MCP tools: run KiCad DRC and ERC](024-mcp-checks/rd.md) | blocked | medium | - | dev | 021 |
| 025 | [MCP tools: run MSpice simulation and simulation tests](025-mcp-simulation/rd.md) | blocked | hard | - | dev | 021, INT-01, INT-09 |
| 026 | [Live event stream for humans and AI, activity log](026-event-listener-log/rd.md) | blocked | hard | - | dev | 021, eda#004 |
| 027 | [AI step log with trace, undo and removal of single steps](027-step-log-undo/rd.md) | blocked | expert | - | dev | 022, 026 |
| 028 | [MCP tools: edit the schematic](028-mcp-sch-edit/rd.md) | blocked | hard | - | dev | 021, eda#002 |
| 029 | [Stepwise engine: `advance_to`, snapshot, restore](029-stepwise-engine/rd.md) | ready | hard | - | dev | none |
| 030 | [Periodic steady state by shooting](030-periodic-steady-state-shooting/rd.md) | blocked | expert | - | dev | 029 |
| 031 | [Period cache](031-period-cache/rd.md) | blocked | expert | - | dev | 029, 030, 018, 019 |
| 033 | [Layout tool: current loops (area, length, estimated inductance)](033-layout-loops/rd.md) | ready | hard | - | dev | 032 (done) |
| 034 | [Layout tool: decoupling capacitors (distance and loop to their IC)](034-layout-decoupling/rd.md) | blocked | medium | - | dev | 033 |
| 035 | [Layout tool: "Mikado" crossings of straight connections](035-layout-crossings/rd.md) | ready | medium | - | dev | 032 (done) |
| 036 | [PCB copper: DC current distribution and voltage drop](036-pcb-dc-current/rd.md) | in-progress | expert | DennisPockrandt | dev | 032 (done) |
| 037 | [PCB thermal: heat spread and electro-thermal coupling over time](037-pcb-thermal/rd.md) | blocked | expert | - | dev | 036 |
| 038 | [Fuse parts: blade, glass, SMD; time-current curve, heat, blowing](038-fuse-parts/rd.md) | blocked | hard | - | dev | 011 |
| 039 | [Test scenario: 200 A by screw into 10 fuses of 24 A, cascade](039-fuse-cascade-scenario/rd.md) | blocked | expert | - | dev | 037, 038 |
| 040 | [PCB bending from screws and connector force (late, draft)](040-pcb-bending/rd.md) | draft | expert | - | dev | 032 |
| 041 | [Timing tolerance per communication protocol (UART, I2C, SPI, CAN, LIN, USB)](041-comm-timing-tolerance/rd.md) | ready | hard | - | dev | none |
| 042 | [MCP tools: layout analysis for AI](042-mcp-layout-tools/rd.md) | blocked | medium | - | dev | 021, 032 (done) |
| 043 | [Protocol draft: error code for endpoint-internal errors; rule for `advance` to now](043-protocol-endpoint-error/rd.md) | ready | medium | - | dev | none |
| 046 | [Current flow on the board as vector field, interactive viewer](046-current-field-viewer/rd.md) | blocked | hard | - | dev | 036 |
| 047 | [EMC: high-frequency return current paths and near field in the viewer](047-hf-return-current-emc/rd.md) | blocked | hard | - | dev | 046, 049 |
| 049 | [PEEC: high-frequency current distribution on the board (R + jωL)](049-peec-hf-current/rd.md) | blocked | expert | - | dev | 036 |
| 050 | [Reject non-finite NMOS, diode and LED parameters](050-finite-device-parameters/rd.md) | ready | easy | - | dev | none |
| 051 | [Probed behavioural current source without function keeps current columns aligned](051-probed-bi-without-function/rd.md) | ready | easy | - | dev | none |
| 052 | [Sparse LU refactor rejects a NaN below the pivot](052-sparse-refactor-nan-pivot-column/rd.md) | ready | medium | - | dev | none |
| 053 | [Main installer: MSpice and Studio, emu and eda optional](053-main-installer/rd.md) | blocked | hard | - | dev | emu#018, 020, legal question "Joint installer" |

## Can start now

- 050, 051, 052: bugs found by cleanup 048 (input checks, probe columns,
  sparse refactor NaN).
- 008: own sparse LU of 006 on `dev` since 2026-12-08.
- 007 and 006 merged 2026-12-08 (own sparse LU on `dev`).
- 003
- 010: library parts in the engine. Start of the part chain 011 to 017.
- 018: pattern detection. Start of 019 and the cache chain.
- 020: version info. Needed by 021, eda#006, studio#007.
- 029: stepwise engine. Start of 030 and 031.
- 033, 035, 036: layout tools on top of 032 (merged 2026-12-09).
  Board physics early (Henry, 2026-12-08): 036 next, then 046 (current field
  viewer) -> 037 (thermal, same viewer). 047 (HF/EMC) after 046 and 049 (PEEC).
- 041: timing tolerance per protocol. Used later by SIL-01.
- 044 merged 2026-12-08: Linux CI green again.
- 048 merged 2026-12-08: cleanup, 23 findings fixed, no behaviour change.
- 005 and 009 merged 2026-12-08: engine uses `mspice-math`, golden data
  from C++ with the same maths; golden 73/73 on Linux and Windows, Linux
  list of 044 removed.
- 045 merged 2026-12-09: trace log `mspice-trace`, `--trace`, `trace stats`,
  `trace compare`.
- 032 merged 2026-12-09: layout analysis core `mspice-layout`,
  `mspice layout info`, config, baseline compare.
- 043: protocol draft code for emulator errors. Start of emu#010.

## Waiting (and why)

- 011: needs 010. 012: needs 011. 013: needs 012.
- 014, 015, 016: need 011 and 012. 017: needs 014 and 016.
- 019: needs 018.
- 021: needs 020 (045 merged 2026-12-09). 022, 023, 024: need 021.
- 025: needs 021, and INT-01 and INT-09 on `dev` (no tickets yet).
- 026: needs 021 and eda#004. 027: needs 022 and 026. 028: needs 021 and
  eda#002.
- 034: needs 033. 037: needs 036. 038: needs 011.
  039: needs 037 and 038. 042: needs 021.
- 040: draft (late, Henry 2026-12-08). Open points in its `rd.md`.
- 053: main installer (Henry, 2026-12-09); needs emu#018 (prebuilt emulator
  package) and 020; no release before the "Joint installer" question in
  `docs/OPEN_QUESTIONS.md` is settled.
- 046, 049: need 036. 047: needs 046 and 049.
- 030: needs 029. 031: needs 029, 030, 018 and 019. 031 may end deferred by its
  own hit-rate measurement (R1).

Same files, no `Needs`: 007, 008, 011, 018, 029 change the transient loop or
`linear_solver.rs`. Merge early, coordinate through `PROGRESS.md`.

## Stale locks

None.

## Open decisions

None.

## Test changes

Entries stay after archiving.

- 001: TC-001-1, CLI golden test, see [TEST_CHANGES.md](../docs/TEST_CHANGES.md)
- 006: TC-006-1, golden cases pin `LinearBackend::Dense` (archived)
- 044: TC-044-1, Linux list in the golden test (archived; removed by 009 R10, done)
- 009: TC-009-1 (`formula_ma` and `Scalar` test use `mspice_math`), TC-009-2 (new golden data, Linux list removed) (archived)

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
| 037 | [PCB thermal: heat spread and electro-thermal coupling over time](037-pcb-thermal/rd.md) | ready | expert | - | dev | 036 (done) |
| 038 | [Fuse parts: blade, glass, SMD; time-current curve, heat, blowing](038-fuse-parts/rd.md) | blocked | hard | - | dev | 011 |
| 039 | [Test scenario: 200 A by screw into 10 fuses of 24 A, cascade](039-fuse-cascade-scenario/rd.md) | blocked | expert | - | dev | 037, 038 |
| 040 | [PCB bending from screws and connector force (late, draft)](040-pcb-bending/rd.md) | draft | expert | - | dev | 032 |
| 041 | [Timing tolerance per communication protocol (UART, I2C, SPI, CAN, LIN, USB)](041-comm-timing-tolerance/rd.md) | ready | hard | - | dev | none |
| 042 | [MCP tools: layout analysis for AI](042-mcp-layout-tools/rd.md) | blocked | medium | - | dev | 021, 032 (done) |
| 043 | [Protocol draft: error code for endpoint-internal errors; rule for `advance` to now](043-protocol-endpoint-error/rd.md) | ready | medium | - | dev | none |
| 047 | [EMC: high-frequency return current paths and near field in the viewer](047-hf-return-current-emc/rd.md) | blocked | hard | - | dev | 046 (done), 049 |
| 049 | [PEEC: high-frequency current distribution on the board (R + jωL)](049-peec-hf-current/rd.md) | ready | expert | - | dev | 036 (done) |
| 050 | [Reject non-finite NMOS, diode and LED parameters](050-finite-device-parameters/rd.md) | ready | easy | - | dev | none |
| 051 | [Probed behavioural current source without function keeps current columns aligned](051-probed-bi-without-function/rd.md) | ready | easy | - | dev | none |
| 052 | [Sparse LU refactor rejects a NaN below the pivot](052-sparse-refactor-nan-pivot-column/rd.md) | ready | medium | - | dev | none |
| 053 | [Main installer: MSpice and Studio, emu and eda optional](053-main-installer/rd.md) | blocked | hard | - | dev | emu#018, 020, legal question "Joint installer" |
| 055 | [Run report as JSON and JUnit XML](055-run-report-json-junit/rd.md) | ready | medium | - | dev | 054 (done) |
| 056 | [GitHub Action and Docker image for circuit tests in CI](056-ci-action-docker/rd.md) | blocked | medium | - | dev | 055 (`--report junit` on `dev`) |
| 057 | [SIL-01 engine side: co-simulation with mspice-emu endpoint](057-sil01-emulator-coupling/rd.md) | blocked | expert | - | dev | 029 (`advance_to`, snapshot, restore on `dev`) |
| 058 | [Example: ESP32-S3 demo circuit with firmware co-simulation](058-example-esp32-demo/rd.md) | blocked | medium | - | dev | 057 (`--cosim`, `--events` on `dev`); emu#020 (demo firmware on emu `dev`) |
| 059 | [Basic examples: RC, buck converter, LED PWM, op-amp](059-examples-basic/rd.md) | ready | easy | - | dev | none |
| 060 | [FFT of transient results: spectrum, THD, SNR, SINAD, SFDR, ENOB](060-fft-analysis/rd.md) | ready | hard | - | dev | none |
| 061 | [DC operating point analysis `.op`](061-operating-point/rd.md) | ready | medium | - | dev | none |
| 062 | [Parameter step `.step`](062-parameter-step/rd.md) | ready | medium | - | dev | none |
| 063 | [Tolerance analysis: Monte Carlo and worst case](063-monte-carlo-worst-case/rd.md) | blocked | hard | - | dev | 062 (step runner on `dev`) |
| 064 | [DC sweep `.dc`](064-dc-sweep/rd.md) | ready | hard | - | dev | none |
| 065 | [AC small-signal analysis `.ac`](065-ac-analysis/rd.md) | blocked | expert | - | dev | 061 (operating point API on `dev`) |
| 066 | [Noise analysis `.noise`](066-noise-analysis/rd.md) | blocked | expert | - | dev | 065 (AC solver on `dev`) |
| 067 | [Pole-zero analysis `.pz` and loop gain](067-pole-zero/rd.md) | blocked | expert | - | dev | 065 (small-signal stamps on `dev`) |
| 068 | [Layout: IPC-2221 trace width check from `layout dc` currents](068-layout-ipc-check/rd.md) | ready | medium | - | dev | none (036 done) |
| 069 | [CLI calculators `mspice calc`](069-cli-calculators/rd.md) | ready | easy | - | dev | none |
| 070 | [Part ratings: voltage, current, power limits and violation count](070-part-ratings-warnings/rd.md) | ready | hard | - | dev | none |
| 071 | [HTML report of a simulation run](071-html-run-report/rd.md) | blocked | medium | - | dev | 055 (report data model on `dev`) |
| 072 | [Import LTspice schematics (`.asc`)](072-ltspice-asc-import/rd.md) | ready | hard | - | dev | none |
| 073 | [Product website with downloads on GitHub Pages](073-download-website/rd.md) | ready | medium | - | dev | none |
| 074 | [Live session: change values while the simulation runs](074-live-session-rpc/rd.md) | blocked | expert | - | dev | 029 (`advance_to`, snapshot, restore on `dev`) |
| 075 | [Trace log as HTML page (`mspice trace ... --html`)](075-trace-html-report/rd.md) | ready | easy | - | dev | none (045 done) |
| 076 | [Getting started guide](076-getting-started/rd.md) | ready | easy | - | dev | none |
| 077 | [Release archives of MSpice with checksums](077-release-archives/rd.md) | ready | medium | - | dev | none |
| 078 | [Laplace controlled sources (`laplace=`)](078-laplace-source/rd.md) | ready | hard | - | dev | none |
| 079 | [Vector fitting: rational models from frequency data](079-vector-fitting/rd.md) | blocked | expert | - | dev | 078 (Laplace source on `dev`, carries the result) |
| 080 | [Model order reduction (PRIMA) for PEEC board networks](080-prima-reduction/rd.md) | blocked | expert | - | dev | 049 (PEEC RLC network of a board on `dev`) |
| 081 | [Exact time steps for linear subcircuits (matrix exponential), measure first](081-exact-linear-steps/rd.md) | ready | expert | - | dev | none |
| 082 | [Golden tests from exact Laplace solutions](082-analytic-golden-tests/rd.md) | ready | medium | - | dev | none |
| 083 | [Periodic steady state by harmonic balance (`.hb`)](083-harmonic-balance/rd.md) | ready | expert | - | dev | none |
| 084 | [Cleanup after 045, 032, 036, 046, 054](084-cleanup/rd.md) | in-progress | medium | DennisPockrandt | dev | none |
| 085 | [Layout tool: Kelvin sense check for shunts (tap position, symmetry, sense pair)](085-layout-kelvin-sense/rd.md) | ready | hard | - | dev | none (032 done) |
| 086 | [Kelvin sense error in percent from `layout dc` (shunts, voltage taps, feedback)](086-kelvin-error-dc/rd.md) | blocked | hard | - | dev | 085 (`[[kelvin]]` config and taps on `dev`) |
| 087 | [Trace redaction: `Authorization` values and home paths inside other paths](087-trace-redaction-fixes/rd.md) | ready | easy | - | dev | none |
| 088 | [Trace record of the CLI matches what the command did](088-trace-cli-record-fields/rd.md) | ready | easy | - | dev | none |
| 089 | [Layout `--compare`: unchanged is `same`; all lists compared and cut](089-layout-compare-precision-lists/rd.md) | ready | medium | - | dev | none |
| 090 | [Layout `dc`: via inside a pad joins the layers](090-dc-via-in-pad/rd.md) | ready | medium | - | dev | none |
| 091 | [Layout `field`: zone outlines on `F&B.Cu`; area ports in `results.pads`](091-field-zones-and-pads/rd.md) | draft | easy | - | dev | Henry: decision R2 |

## Releases

Open release: **0.1.0** ([plan](../docs/RELEASE_0.1.0.md)). Next: 0.2.0
([plan](../docs/RELEASE_0.2.0.md)). Order: cleanup ticket, then open-release
"Must" tickets (critical path first), then any `ready` ticket.

- 0.1.0 Must: 020, 050, 051, 052, **054 → 055 → 056**, 059, 061, 073, 076, 077.
  Nice: 003, 068, 069, 075.
- 0.2.0 Must: 010, **029 → 057 → 058**, 043, 053. Nice: 060, 062, 070.
  Start 029 and 057 now (longest path).
- Later: all other open tickets.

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
- 033, 035: layout tools on top of 032 (merged 2026-12-09).
- 036 merged 2026-12-09: `mspice layout dc`. 037, 049 can start.
- 046 merged 2026-12-09: `mspice layout field` (current flow viewer).
  Board physics order (Henry, 2026-12-08): 037 (thermal, same viewer) next.
  047 (HF/EMC) after 049 (PEEC).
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
- New 2026-12-09 (Henry): 054 (start of CI pack), 059, 060, 061, 062, 064,
  068, 069, 070, 072, 073, 075. Order for release 0.1.0:
  [docs/RELEASE_0.1.0.md](../docs/RELEASE_0.1.0.md).
- 076, 077: new 2026-12-09, release 0.1.0.
- 078, 081, 082, 083: new 2026-12-09, release later (Henry): Laplace
  source, exact linear steps (measure first), analytic golden tests, harmonic balance.
- 087 to 091: bugs found by cleanup 084 (2026-12-09). 090 (via in pad gives E0900) matters most for real boards.
- 085: new 2026-12-09 (Henry): Kelvin sense check for shunts. After cleanup 084.

## Waiting (and why)

- 011: needs 010. 012: needs 011. 013: needs 012.
- 014, 015, 016: need 011 and 012. 017: needs 014 and 016.
- 019: needs 018.
- 021: needs 020 (045 merged 2026-12-09). 022, 023, 024: need 021.
- 025: needs 021, and INT-01 and INT-09 on `dev` (no tickets yet).
- 026: needs 021 and eda#004. 027: needs 022 and 026. 028: needs 021 and
  eda#002.
- 034: needs 033. 038: needs 011.
  039: needs 037 and 038. 042: needs 021.
- 040: draft (late, Henry 2026-12-08). Open points in its `rd.md`.
- 053: main installer (Henry, 2026-12-09); needs emu#018 (prebuilt emulator
  package) and 020; no release before the "Joint installer" question in
  `docs/OPEN_QUESTIONS.md` is settled.
- 047: needs 049 (046 merged).
- 030: needs 029. 031: needs 029, 030, 018 and 019. 031 may end deferred by its
  own hit-rate measurement (R1).

Same files, no `Needs`: 007, 008, 011, 018, 029 change the transient loop or
`linear_solver.rs`. Merge early, coordinate through `PROGRESS.md`.
- 054 merged 2026-12-09: 5 merged tickets since 048, cleanup 084 is due (takes priority over new feature tickets).
- 055: ready (054 merged 2026-12-09). 056, 071: need 055.
- 057: needs 029. 058: needs 057 and emu#020. 074: needs 029.
- 063: needs 062. 065: needs 061. 066, 067: need 065.
- 079: needs 078. 080: needs 049.
- 086: needs 085 (`[[kelvin]]` config and taps).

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

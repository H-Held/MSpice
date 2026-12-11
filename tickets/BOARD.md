# Ticket board

Last updated: 2026-12-11. Rules: [README.md](README.md). Only the state on `dev`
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
| 021 | [mspice-kicad core: MCP server, KiCad connection, security, version check](021-kicad-mcp-core/rd.md) | ready | expert | - | dev | 020 (done) |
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
| 053 | [Main installer: MSpice and Studio, emu and eda optional](053-main-installer/rd.md) | blocked | hard | - | dev | emu#018, 020 (done), legal question "Joint installer" |
| 057 | [SIL-01 engine side: co-simulation with mspice-emu endpoint](057-sil01-emulator-coupling/rd.md) | blocked | expert | - | dev | 029 (`advance_to`, snapshot, restore on `dev`) |
| 058 | [Example: ESP32-S3 demo circuit with firmware co-simulation](058-example-esp32-demo/rd.md) | blocked | medium | - | dev | 057 (`--cosim`, `--events` on `dev`); emu#020 (demo firmware on emu `dev`) |
| 060 | [FFT of transient results: spectrum, THD, SNR, SINAD, SFDR, ENOB](060-fft-analysis/rd.md) | ready | hard | - | dev | none |
| 062 | [Parameter step `.step`](062-parameter-step/rd.md) | ready | medium | - | dev | none |
| 063 | [Tolerance analysis: Monte Carlo and worst case](063-monte-carlo-worst-case/rd.md) | blocked | hard | - | dev | 062 (step runner on `dev`) |
| 064 | [DC sweep `.dc`](064-dc-sweep/rd.md) | ready | hard | - | dev | none |
| 065 | [AC small-signal analysis `.ac`](065-ac-analysis/rd.md) | ready | expert | - | dev | 061 (done) |
| 066 | [Noise analysis `.noise`](066-noise-analysis/rd.md) | blocked | expert | - | dev | 065 (AC solver on `dev`) |
| 067 | [Pole-zero analysis `.pz` and loop gain](067-pole-zero/rd.md) | blocked | expert | - | dev | 065 (small-signal stamps on `dev`) |
| 068 | [Layout: IPC-2221 trace width check from `layout dc` currents](068-layout-ipc-check/rd.md) | ready | medium | - | dev | none (036 done) |
| 069 | [CLI calculators `mspice calc`](069-cli-calculators/rd.md) | ready | easy | - | dev | none |
| 070 | [Part ratings: voltage, current, power limits and violation count](070-part-ratings-warnings/rd.md) | ready | hard | - | dev | none |
| 071 | [HTML report of a simulation run](071-html-run-report/rd.md) | ready | medium | - | dev | 055 (done) |
| 072 | [Import LTspice schematics (`.asc`)](072-ltspice-asc-import/rd.md) | ready | hard | - | dev | none |
| 074 | [Live session: change values while the simulation runs](074-live-session-rpc/rd.md) | blocked | expert | - | dev | 029 (`advance_to`, snapshot, restore on `dev`) |
| 075 | [Trace log as HTML page (`mspice trace ... --html`)](075-trace-html-report/rd.md) | ready | easy | - | dev | none (045 done) |
| 078 | [Laplace controlled sources (`laplace=`)](078-laplace-source/rd.md) | ready | hard | - | dev | none |
| 079 | [Vector fitting: rational models from frequency data](079-vector-fitting/rd.md) | blocked | expert | - | dev | 078 (Laplace source on `dev`, carries the result) |
| 080 | [Model order reduction (PRIMA) for PEEC board networks](080-prima-reduction/rd.md) | blocked | expert | - | dev | 049 (PEEC RLC network of a board on `dev`) |
| 081 | [Exact time steps for linear subcircuits (matrix exponential), measure first](081-exact-linear-steps/rd.md) | ready | expert | - | dev | none |
| 082 | [Golden tests from exact Laplace solutions](082-analytic-golden-tests/rd.md) | ready | medium | - | dev | none |
| 083 | [Periodic steady state by harmonic balance (`.hb`)](083-harmonic-balance/rd.md) | ready | expert | - | dev | none |
| 085 | [Layout tool: Kelvin sense check for shunts (tap position, symmetry, sense pair)](085-layout-kelvin-sense/rd.md) | ready | hard | - | dev | none (032 done) |
| 086 | [Kelvin sense error in percent from `layout dc` (shunts, voltage taps, feedback)](086-kelvin-error-dc/rd.md) | blocked | hard | - | dev | 085 (`[[kelvin]]` config and taps on `dev`) |
| 087 | [Trace redaction: `Authorization` values and home paths inside other paths](087-trace-redaction-fixes/rd.md) | ready | easy | - | dev | none |
| 088 | [Trace record of the CLI matches what the command did](088-trace-cli-record-fields/rd.md) | ready | easy | - | dev | none |
| 089 | [Layout `--compare`: unchanged is `same`; all lists compared and cut](089-layout-compare-precision-lists/rd.md) | ready | medium | - | dev | none |
| 090 | [Layout `dc`: via inside a pad joins the layers](090-dc-via-in-pad/rd.md) | ready | medium | - | dev | none |
| 091 | [Layout `field`: zone outlines on `F&B.Cu`; area ports in `results.pads`](091-field-zones-and-pads/rd.md) | draft | easy | - | dev | Henry: decision R2 |
| 093 | [Action: report name of a netlist without extension in a dotted directory](093-action-report-name/rd.md) | ready | easy | - | dev | none |
| 098 | [20-bit power monitor with I²C (compatible INA228), full simulation](098-ina228-power-monitor-i2c/rd.md) | blocked | expert | - | dev | 010, 011 |
| 099 | [20-bit power monitor with SPI (compatible INA229)](099-ina229-power-monitor-spi/rd.md) | blocked | hard | - | dev | 098 |
| 101 | [Decoupling: manufacturer reference layout, per-pin assignment, DC-DC hot loop](101-decoupling-reference-layout/rd.md) | blocked | hard | - | dev | 034 |
| 102 | [Decoupling: apply the manufacturer reference layout automatically](102-decoupling-apply-reference/rd.md) | blocked | hard | - | dev | 101, 022 |
| 105 | [Conducted emissions: LISN, receiver detectors, limit lines](105-conducted-emissions/rd.md) | blocked | hard | - | dev | 060 |
| 106 | [Supply current follows the firmware: MCU power states, current peaks, tests](106-firmware-power-model/rd.md) | blocked | expert | - | dev | 057, 097 |
| 108 | [Autorouter: differential pairs, length matching, priorities, post-processing](108-autorouter-extensions/rd.md) | blocked | expert | - | dev | 107 |
| 110 | [Layout check: stray field of inductors into nearby traces](110-layout-inductor-stray-field/rd.md) | blocked | expert | - | dev | 109 |
| 111 | [More calculators: wire cross-section, shunt, inductor ripple, decoupling](111-calc-wire-shunt/rd.md) | blocked | medium | - | dev | 069 |
| 112 | [Monte Carlo live: results and statistics as a stream while the runs go](112-monte-carlo-live-stream/rd.md) | blocked | hard | - | dev | 063 |
| 113 | [Live analysis while placing: layout checks and Monte Carlo rerun on every board change](113-live-placement-analysis/rd.md) | blocked | expert | - | dev | 112 |
| 114 | [MCP tool: create a new part (library, symbol, footprint, manufacturer reference layout)](114-mcp-create-part/rd.md) | blocked | hard | - | dev | 021, 101 |
| 117 | [`--fixed-step`: a PULSE/PWL ramp into a B source with a threshold aborts](117-fixed-step-ramp-threshold/rd.md) | in-progress | medium | DennisPockrandt | dev | none |
| 118 | [Transient: fixed limit of 3 million steps stops long switching runs](118-transient-step-limit/rd.md) | in-progress | easy | DennisPockrandt | dev | none |
| 119 | [`--fixed-step`: small currents next to fast switching are wrong by a factor of 10](119-fixed-step-small-currents/rd.md) | in-progress | hard | DennisPockrandt | dev | none |
| 120 | [SPICE import: diode `rs`, BJT `rb`, `re`, `rc`](120-diode-bjt-series-resistance/rd.md) | in-progress | medium | DennisPockrandt | dev | none |
| 121 | [Test `c14_read_only_folder_is_e1333` fails when run as root](121-root-read-only-test/rd.md) | in-progress | easy | DennisPockrandt | dev | none |
| 122 | [Build from source on Windows: name the toolchain and linker it needs](122-windows-build-prerequisites/rd.md) | in-progress | easy | DennisPockrandt | dev | none |
| 123 | [Protocol draft: multi-byte `uart` input after an early stop](123-protocol-uart-early-stop/rd.md) | in-progress | easy | DennisPockrandt | dev | none |
| 117 | [`--fixed-step`: a PULSE/PWL ramp into a B source with a threshold aborts](117-fixed-step-ramp-threshold/rd.md) | ready | medium | - | dev | none |
| 118 | [Transient: fixed limit of 3 million steps stops long switching runs](118-transient-step-limit/rd.md) | ready | easy | - | dev | none |
| 119 | [`--fixed-step`: small currents next to fast switching are wrong by a factor of 10](119-fixed-step-small-currents/rd.md) | ready | hard | - | dev | none |
| 120 | [SPICE import: diode `rs`, BJT `rb`, `re`, `rc`](120-diode-bjt-series-resistance/rd.md) | ready | medium | - | dev | none |
| 121 | [Test `c14_read_only_folder_is_e1333` fails when run as root](121-root-read-only-test/rd.md) | ready | easy | - | dev | none |
| 122 | [Build from source on Windows: name the toolchain and linker it needs](122-windows-build-prerequisites/rd.md) | ready | easy | - | dev | none |
| 123 | [Protocol draft: multi-byte `uart` input after an early stop](123-protocol-uart-early-stop/rd.md) | ready | easy | - | dev | none |
| 124 | [Ctrl+C: one handler per process for `report --watch` and `route`](124-ctrl-c-one-handler/rd.md) | in-progress | easy | DennisPockrandt | dev | none |
| 125 | [Route: grid margin too small when the required distance is below 0.875 grid](125-route-margin-small-clearance/rd.md) | in-progress | medium | DennisPockrandt | dev | none |
| 126 | [Route: hang or panic on extreme input instead of an error](126-route-extreme-input/rd.md) | in-progress | medium | DennisPockrandt | dev | none |
| 127 | [Robust: drift label `7.000000000000001%` and drift of interference functions](127-robust-drift-label-and-functions/rd.md) | in-progress | easy | DennisPockrandt | dev | none |
| 128 | [Interference: EFT pulse index at a breakpoint is off by one](128-eft-pulse-at-breakpoint/rd.md) | in-progress | medium | DennisPockrandt | dev | none |
| 129 | [Interference: `telegraph` builds an unlimited point list](129-telegraph-size-limit/rd.md) | in-progress | easy | DennisPockrandt | dev | none |
| 130 | [Report: `--checks ""` says `all excluded`](130-report-empty-checks/rd.md) | in-progress | easy | DennisPockrandt | dev | none |
| 131 | [Ferrite bead: libcheck accepts 0 Hz in `z_vs_frequency`, the engine rejects it](131-bead-zero-frequency/rd.md) | in-progress | easy | DennisPockrandt | dev | none |
| 132 | [Version tests hard-code `0.1.0-dev`](132-version-tests-follow-cargo/rd.md) | in-progress | easy | DennisPockrandt | dev | none |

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

- 124 to 132: bugs found by cleanup 116 (2026-12-11), all `Needs: none`. 125 and 126 share `mspice-route`; 128 and 129 share the interference code.
- 117 to 123: bugs and gaps found by the ultrasonic board simulation (Lucas, 2026-12-11). All `Needs: none`, can run in parallel: 117, 118, 119 share `transient.rs` (merge early), 123 shares `docs/protocol/DRAFT.md` with 043; 120, 121, 122 touch separate files.
- 096, 097, 100, 103, 104, 107, 109: Henry's request of 2026-12-11 (report,
  power message, robustness, modal analysis, interference, autorouter, inductors).
- 050, 051, 052: bugs found by cleanup 048 (input checks, probe columns,
  sparse refactor NaN).
- 008: own sparse LU of 006 on `dev` since 2026-12-08.
- 007 and 006 merged 2026-12-08 (own sparse LU on `dev`).
- 003
- 010: library parts in the engine. Start of the part chain 011 to 017.
- 018: pattern detection. Start of 019 and the cache chain.
- 020 merged 2026-12-11: `mspice --version --json`, `check_compat`. 021 ready; eda#006, studio#007 can use it.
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
- 094 merged 2026-12-11: cleanup after 020, 059, 061, 076, 073; 6 refactors, no bug.
- 093: bug found by cleanup 092 (2026-12-11): report name of the CI action.
- 087 to 091: bugs found by cleanup 084 (2026-12-09). 090 (via in pad gives E0900) matters most for real boards.
- 085: new 2026-12-09 (Henry): Kelvin sense check for shunts. After cleanup 084.

## Waiting (and why)

- 112: needs 063. 113: needs 112. 114: needs 021 and 101 (Henry, 2026-12-11).
- 098: needs 010 and 011. 099: needs 098. 101: needs 034. 102: needs 101 and
  022. 105: needs 060. 106: needs 057 and 097. 108: needs 107. 110: needs 109.
  111: needs 069 (all Henry, 2026-12-11).
- 011: needs 010. 012: needs 011. 013: needs 012.
- 014, 015, 016: need 011 and 012. 017: needs 014 and 016.
- 019: needs 018.
- 022, 023, 024: need 021.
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
- 054 merged 2026-12-09: 5 merged tickets since 048, cleanup 084 done 2026-12-09 (bugs: 087 to 091).
- 055 and 056 merged 2026-12-09: critical path of 0.1.0 done; 071 ready.
- 051 merged 2026-12-09: 5 merged tickets since 084, cleanup 092 done 2026-12-11 (bug: 093).
- 057: needs 029. 058: needs 057 and emu#020. 074: needs 029.
- 063: needs 062. 066, 067: need 065.
- 061 merged 2026-12-11: `.op`, `Circuit::operating_point`. 065 ready.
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
- 061: TC-061-1, slow netlist of the 059 example check C7 (archived)
- 095: TC-095-1 E1040 text `largest update`; TC-095-2 stricter licence page check
- 115: TC-115-1 VERSION.md examples compared without `-dev`

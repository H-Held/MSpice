# 057 - SIL-01 engine side: co-simulation with mspice-emu endpoint

- Status: blocked
- Difficulty: expert (time master over socket, event location, rollback, timeouts)
- Task: SIL-01 (engine side)
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/057-sil01-coupling
- Merge into: dev
- Needs: 029 (`advance_to`, snapshot, restore on `dev`)
- Related: 043 (endpoint error code), 041 (UART tolerance), emu#010, emu#012 (protocol trace), ENG-09 (logic gates, not needed here)
- Decision: none
- Version impact: Y

## Goal

Circuit and real firmware run together. MSpice is time master and drives
one or more mspice-emu endpoints by the protocol in
`docs/protocol/DRAFT.md`. Base of the product acceptance (ESP32 example in
Studio).

## Requirements

- R1: `mspice run <netlist> --cosim <file.toml>`. File: `[[endpoint]]` with
  `name`, `address` (`tcp:<host>:<port>` or `unix:<path>`), `timeout_ms`,
  and `[[endpoint.pin]]` with `pin` (endpoint pin name), `net`, `mode`
  (`out` or `in`), `v_high`, `v_low`, `r_out` (out), `threshold_low`,
  `threshold_high` (in, hysteresis).
- R2: Handshake and pin map as in DRAFT sections 5 and 6. Capabilities
  offered by engine: `pwm`, `pulses`, `uart`, `sample`, `checkpoint`.
- R3: Output pin: `edge` sets an ideal source with `r_out` to `v_high` or
  `v_low` at the event time. `pwm`, `pulses` give the same waveform as single
  edges.
- R4: Input pin: engine detects threshold crossings with hysteresis and sends
  `edge` with the located crossing time (error ≤ max step).
- R5: `uart` out: bytes become edges on the pin with the given baud rate;
  `uart` in: engine decodes UART from net voltage only if pin has
  `uart_baud` set, and sends bytes.
- R6: Time loop: `advance {until}` per accepted engine step window; early
  stop on output event; restore through 029 snapshots when an input event
  lies before already granted time, as DRAFT section 7 requires.
- R7: `--events <file>`: JSON lines `{"t":<s>,"endpoint","pin","kind":"edge|uart|pwm","value"}`
  for every pin event in both directions. Read by studio#010.
- R8: End of run: `bye` to every endpoint, sockets closed, no process left.
- R9: Docs `docs/api/cosim.md`: config format, timing rules, errors.

## Edge cases and errors

- Endpoint not reachable: `error E1020: endpoint <name>: cannot connect to <address>: <reason>`, exit 1, no CSV.
- No common protocol version: `error E1021: endpoint <name>: protocol <found> not supported, engine supports <list>`, exit 1, `bye` sent.
- Endpoint misses `T_REPLY`: `error E1022: endpoint <name>: no reply within <ms> ms`, exit 1, run stops, CSV up to `t_acc` written with last line `# stopped at <t> s`.
- Endpoint sends `bye` with error code: `error E1023: endpoint <name> stopped: <code> <text>`, exit 1, same partial CSV.
- Pin in config unknown to endpoint: `error E1024: endpoint <name>: unknown pin '<pin>'`, exit 1.
- Net unknown in netlist: `error E1025: cosim pin <pin>: unknown net '<net>'`, exit 1, nothing connected.
- Two pins of `mode = out` on one net: `error E1026: net '<net>' driven by two endpoint pins (<a>, <b>)`, exit 1.

## Affected areas

- New crate `crates/mspice-cosim/` (protocol client, CBOR/JSON framing), engine hooks in `crates/mspice-core/`, `crates/mspice-cli/` (`--cosim`, `--events`), `docs/api/cosim.md`, `CHANGELOG.md`, `THIRD_PARTY.md` if a CBOR crate is added.

## Out of scope

- Starting the emulator process (Studio, studio#009; tests start it themselves).
- Logic gate engine ENG-09. Hardware adapters. Windows named pipes (TCP works on Windows).

## Decisions and assumptions

- 2026-12-09: SIL-01 here includes own threshold detection for input pins, so ENG-09 is not needed (assumed). TASKS.md lists ENG-09 as dependency; Henry may reorder.
- 2026-12-09: Config in TOML file next to the netlist, not in the netlist (assumed): pin maps are long and tool-written.
- 2026-12-09: Error range E1020–E1029 (assumed).

## Team

- engine: time loop, rollback, pin sources and threshold detection in `mspice-core`, expert
- protocol: `mspice-cosim` client, framing, timeouts, errors, conformance tests against emu fake endpoint, hard
- Shared contract first: `tickets/057-sil01-emulator-coupling/contract.md` (trait between engine loop and protocol client).

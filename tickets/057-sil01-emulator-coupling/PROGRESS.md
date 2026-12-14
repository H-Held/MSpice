# 057 - Progress

Updated: 2026-12-14 13:30 UTC

## State

Plan written. No code yet.

## Plan

Loop model: DRAFT section 7 ("engine computes speculatively up to `until`,
keeps own snapshots, restores after early stop"). Endpoint-first loop
rejected: mspice-emu offers no `checkpoint` (`endpoint.rs:188`
`NOT_IMPLEMENTED = ["checkpoint"]`), and `sample` needs the circuit computed
before `advance`.

Steps, one commit each:

1. engine (`mspice-core`): pin drivers.
   - `Circuit::pin_driver(net, PinDrive {low, high, ohms}, high_at_start)`:
     Norton form = resistor `ohms` net-ground + driven current source
     `level / ohms` into net. Same node voltage as ideal source + `r_out`,
     no extra node in the CSV.
   - Level schedule per driver in the run state (snapshot/restore).
     `DriveSegment {start_ps, items [(level, ps)], repeat, idle}`: edge,
     `pwm`, `pulses`, UART bytes. Left-continuous: level changes just after
     the boundary. Boundaries are breakpoints, found with the same tolerance
     as piece ends, so `pwm` = same edges sent one by one (C4).
   - `Transient::drive(driver, segment)`, `Transient::advance_past(t)` (steps
     until time >= t, no breakpoint at t: protocol windows do not change the
     step sequence). Codes E0355-E0357 in `stepwise/drive.rs`.
   - Existing devices unchanged: drive only checked inside the `shaped` I
     branch. Golden and bench results must stay bit-identical.
2. cosim crate `crates/mspice-cosim`: value model, own CBOR codec (subset of
   RFC 8949 the draft allows; no new dependency), JSON lines via
   `serde_json`, framing, typed messages with strict field checks (P0004
   texts of section 10), transport `tcp:`/`unix:`, timeouts T_HELLO,
   T_FRAME, T_REPLY, T_BYE. Config TOML via `mspice_libformat::toml`
   (positions). Unit tests with RFC 8949 byte vectors.
3. cosim: time loop.
   - Window: snapshot S at circuit time T; `advance_past(T + max_step)`
     (longer while a UART frame on an input pin is open); `until` =
     ceil(t_reached) in ps.
   - Inputs: threshold crossings with hysteresis from the new samples,
     linear interpolation between samples (error <= one step <= max step).
     UART decode only for pins with `uart_baud`; such pins send `uart`, no
     `edge`.
   - `checkpoint` (if agreed) before `advance`; send inputs in
     `[t_acc, until]`; `advance`; answer `sample` from the samples.
   - `stopped` horizon: keep speculative run. `stopped` event at `t_e`:
     restore S, `advance_to(t_e)`, apply output events as drive segments.
   - Inputs re-derived after restore can differ (input "before granted
     time"): with `checkpoint` agreed, `restore` endpoint + redo the window
     once (landing at `t_e`); else corrective input at `t_acc` (late,
     notice).
   - Several endpoints: same `until`, shrinks to the earliest early stop.
4. cli: `--cosim <toml>`, `--events <jsonl>`, errors E1020-E1026 (texts of
   rd.md), E1027 config file, E1028 protocol error found by the engine,
   E1029 pin setup the endpoint cannot do. Partial CSV with
   `# stopped at <t> s` for E1022/E1023/E1028.
5. tests: fake endpoint (JSON lines, `serde_json`, independent of the
   crate codec) in `crates/mspice-cosim/tests/support/fake.rs`; one test per
   eval check C1-C22 (C16 real ESP32: not here, see below); one `#[ignore]`
   test against real `mspice-emu serve --target scripted` (env
   `MSPICE_EMU`).
6. docs/api/cosim.md, CHANGELOG, TASKS, SUMMARY.

## Next step

Step 1.

## Decisions and assumptions

- 2026-12-14: own CBOR codec, no crate: draft allows a small subset
  (definite lengths, no tags); avoids THIRD_PARTY/deny change.
- 2026-12-14: out pins start at `v_low` (emu scripted: all pins low; draft
  silent). In pins: initial level from the operating point; `edge` at t=0
  only if high.
- 2026-12-14: optional config keys `encoding` (default `cbor`), `target`
  (default first target of the endpoint), `uart_format` (default `8N1`),
  mode `adc` (engine offers `sample`).

## Rejected approaches

- Endpoint first, circuit after (needs `checkpoint`, emu has none; `sample`
  could not be answered).
- Ideal V source + resistor: extra internal node in the CSV.
- `advance_to(until)` per window: piece ends become breakpoints; `pwm` and
  single edges would give different steps (C4).

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems

- C16 (real ESP32-S3 blink, 20 ms): needs QEMU downloads; try with emu-046
  downloads, else open point.

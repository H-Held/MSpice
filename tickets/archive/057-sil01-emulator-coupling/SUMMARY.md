# 057 - Summary

- Result: done. R1 to R9 met; eval C1 to C22 pass (C16 against real
  ESP32-S3 `blink` in QEMU, see below).
- New crate `lohuwika-cosim` (value model, own CBOR codec, JSON lines, framing,
  session, config, pin logic, time loop); engine hooks in `lohuwika-core`
  (`Circuit::pin_driver`, `Transient::drive`, `Transient::advance_past`,
  E0355 to E0357); CLI `lohuwika run --cosim <toml> [--events <file>]`.
  No new dependency (`serde_json` was already in the tree). Version impact: Y.
- Commits: `d812311` plan, `a0cbecb` engine, `8460b56` cosim crate,
  `a4b7858` edge ramp, `a778e71` CLI, tests, docs, then C16 test and
  summary. Not merged, not pushed.

## Requirements and eval checks

| # | Req | Result (tests in `crates/lohuwika-cli/tests/cosim.rs` unless named) |
|---|---|---|
| C1 | R1, R2 | pass `c01_handshake_and_run`: hello, capabilities, pinmap, increasing `until`, run to tstop |
| C2 | R1 | pass `c02_config_without_address`: `E1027: <file>:1:1: missing key 'address' in [[endpoint]]` |
| C3 | R3 | pass `c03_c09_edge_drives_the_pin`: 50 % crossing in [1 ms, 1 ms + 1 us] |
| C4 | R3 | pass `c04_pwm_equals_single_edges` (CSV within 1e-9, time column equal); engine level bit for bit `pin_drive::pwm_equals_single_edges_bit_for_bit` |
| C5 | R4 | pass `c05_input_crossing_is_located`: edge within 1 us of 2.300 ms |
| C6 | R4 | pass `c06_noise_inside_hysteresis_sends_nothing` (narrow band: >= 18 edges) |
| C7 | R5 | pass `c07_uart_output_becomes_edges`: event `[65]`, bit edges within 1 %, 8.68 us/bit |
| C8 | R6 | pass `c08_rollback_with_restore` (fake got `restore`, CSV = order without rollback); `c08_without_checkpoint_input_is_late` (notice) |
| C9 | R7 | pass in `c03_c09_...`: exact line |
| C10 | R8 | pass `c10_c11_...`: `bye done`, port closed |
| C11 | - | pass `c10_c11_...`: E1020 text, < 6 s, no CSV |
| C12 | R2 | pass `c12_no_common_version`: E1021, fake got `bye` P0001 |
| C13 | - | pass `c13_c20_timeout`: E1022 < 2 s, `# stopped at`, `bye` P0006 |
| C14 | - | pass `c14_endpoint_bye_with_code`: `E1023: endpoint u1 stopped: P0014 <text>` |
| C15 | - | pass `c15_pin_and_net_errors`: E1024, E1025, E1026 exact |
| C16 | - | pass `speed_slow::c16_esp32s3_blink_on_a_led` (ignored, env): 84 ms, >= 40 GPIO2 edges 1 ms apart +-1 %, first at 43.0 ms (boot), 20 rising crossings on LED net, 2 ms apart, each <= 10 us after its event. Deviation: `blink` toggles every 1 ms, so 20 rising edges need 40 ms after boot, rising period 2 ms (eval wording "1 ms period" = toggle interval) |
| C17 | R5 | pass `c17_uart_input_only_with_uart_baud` (with baud: 1 byte 0x41, no edges) |
| C18 | R6 | pass `c18_input_at_t_acc_needs_no_restore` |
| C19 | R7 | pass `c19_no_events_file_without_option`; `--events` without `--cosim`: usage error |
| C20 | R8 | pass `c13_c20_timeout`: closed within 1 s, port closed |
| C21, C22 | R9 | pass `c21_c22_cosim_doc_links`; also every E10xx used in the sources has a row |

Also: `adc_sample_gets_the_node_voltage` (+ missing capability E1029),
`endpoint_protocol_error_is_answered_with_bye` (E1028, P0010),
`lohuwika-cosim/tests/conformance.rs` (all 23 lines of `power.jsonl` through the
client checks), unit tests (RFC 8949 vectors, config line:col, DRAFT texts,
UART, detector), `real_lohuwika_emu_scripted` (`#[ignore]`, env `LOHUWIKA_EMU`):
passed against lohuwika-emu `dev` `7c061c1`, CBOR and JSON.

## C16 run (2026-12-14)

lohuwika-emu `dev` `7c061c1` (scratch worktree, `downloads` linked to a shared
download folder with QEMU and built examples), `cargo build --release -p
lohuwika-emu`, then from the repo root:

```sh
LOHUWIKA_EMU=<emu>/target/release/lohuwika-emu LOHUWIKA_EMU_ROOT=<emu> \
  cargo test --release -p lohuwika-cli --test cosim -- --ignored
```

`test result: ok. 2 passed; 0 failed; 0 ignored; ... 20 filtered out;
finished in 5.88s`. The test starts `serve --target esp32s3 --firmware
downloads/examples/esp32s3/blink.bin` (CBOR) in `<emu>`. After the run no
`lohuwika-emu` or QEMU process was left. By hand (62 ms): 19 edges, first
`t 0.043003656`, exit 0, 3.6 s.

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (at `a778e71` minus clippy fixes) | 1336 passed, 0 failed, 9 ignored |
| `cargo test --release -p lohuwika-cli --test cosim` (`a778e71`, 3 runs) | `test result: ok. 20 passed; 0 failed; 1 ignored` |
| `cargo test --release -p lohuwika-cosim` (`a778e71`) | lib 12, conformance 2, doc 1 passed |
| golden (`lohuwika-core --test golden`) | 3 passed |
| `bench_circuits` checksums Base `4ac897f` = branch | `efdb8e705b16caf4`, `f3bedd35684fe01e`, `128d0d6bb9d277f9`, `e2cbd93d2e12a28e`, `e2b07d02ed7f317b` |
| `cargo fmt --all --check` | pass |
| clippy `-D warnings`, Docker `rust:1.100` | pass |
| `cargo deny check` | `advisories ok, bans ok, licenses ok, sources ok` |

## Decisions

- 2026-12-14: loop = DRAFT section 7 (engine speculates with own snapshots).
  Windows of one max step via `advance_past` (no breakpoint): windows do not
  change the steps, so `pwm` = single edges bit for bit.
- 2026-12-14: pin driver in Norton form (R to ground + current source), no
  extra CSV column. Level change as ramp `t_edge` (default 1 ns, 0 = ideal):
  an ideal step into the LED of C3 stopped Newton at dt 1e-13 s.
- 2026-12-14: extra codes E1027 (config/events file), E1028 (protocol error
  found by the engine, connection lost), E1029 (target, mode, capability).
- Optional config keys beyond rd: `encoding`, `target`, `t_edge`,
  `uart_format`, mode `adc`. Out pins start low; in pins send a first edge
  only when high at 0. `pwm` dead time delays both edges (draft silent).
- Several endpoints: lockstep, an endpoint past the earliest early stop
  goes back by `restore` (needs `checkpoint`); else late input + notice.
- 2026-12-14: Henry confirmed the codes, `t_edge` 1 ns, keys, `adc`,
  out pins low and dead time on both edges (mail to Dennis).
- Rejected: endpoint-first loop (emu has no `checkpoint`; `sample` needs the
  circuit first); a CBOR crate (own codec, small subset).

## Open points

1. C16 runs only by hand (env); not in CI.
2. lohuwika-emu has no `checkpoint` (`bridge/src/protocol/endpoint.rs:188`):
   with emu, inputs found late go to `t_acc` with a notice.
3. lohuwika-emu `decode_bye` accepts only P0001 to P0013
   (`bridge/src/protocol/message.rs:1242`); P0014 waits for emu#010.
4. Done: Henry confirmed 2026-12-14 (mail to Dennis): E1027 to E1029,
   `t_edge` default 1 ns, the optional keys and mode `adc`, out pins start
   low, `pwm` dead time delays both edges.
5. `contract.md` of the Team section not written: the contract is the
   `lohuwika-cosim` API (`session`, `run`).
6. `docs/TASKS.md` SIL-01 set to `in progress`; ENG-09 dependency not needed.

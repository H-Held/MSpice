# 029 - Summary

- Result: done. `Transient` (`new`, `start`, `advance_to`, `snapshot`,
  `restore`, `result`, `into_result`, `time`) and `Snapshot` (`Clone`,
  `size_bytes`, `time`, `solver_time`) in `lohuwika_core::sim::circuit`
  (`stepwise.rs`). Time loop of `transient.rs` moved into `Run`
  (`start`, `advance`, `finish`; `capture`/`apply` = `RunState`);
  `Circuit::run` = start + advance(stop). Results bit-identical.
- Merged into: dev (by the main session). Version impact: Y.
- Last complete progress: `0143efa` (`PROGRESS.md`).

## Requirements and eval checks

| # | Req | Result |
|---|---|---|
| C1 | R1 | pass: `step029_c01`, doc test `stepwise` (line 15); v(out) at tau within 1e-3 of `1-exp(-1)` |
| C2 | R1 | pass: `step029_c02`, `E0352: advance_to called before start` exact; also snapshot, restore, result, failed start |
| C3 | R2 | pass: 5 bench checksums Base `abc8eaf` = branch (`efdb8e705b16caf4`, `f3bedd35684fe01e`, `128d0d6bb9d277f9`, `e2cbd93d2e12a28e`, `e2b07d02ed7f317b`); golden 3/3 (73 cases), CLI golden `cli_binary` 6/6; `step029_run_equals_one_piece` (5 circuits, samples and counters) |
| C4 | R2 | pass: unit test `transient::tests::step029_c04_*`: one flipped bit of one node voltage after restore, and a not restored step size, both change the samples |
| C5 | R3 | pass: 7 unequal pieces = one `run` with `Circuit::breakpoint` at the piece ends, bit for bit: RC, diode chain 20, MOS bank 4; also predictor RLC and switch/gate-driver circuit |
| C6 | R3 | pass: `E0350: advance_to: time 0.0001 is before current time 0.0002`, samples unchanged, run continues identically |
| C7 | R4 | pass: snapshot 40 %, run, restore, run: identical samples and counters; RC, diode chain, MOS bank 4, predictor RLC, matrix/Jacobian reuse + predicted guess, BDF2 |
| C8 | R4 | pass: `E0351: restore: snapshot belongs to another circuit` for another `Circuit` and for the same circuit changed since; state unchanged |
| C9 | R4 | pass: no noise/RNG source in the engine (checked: only `firmware.rs` pin bridge has an RNG, not in the transient); gate driver with scheduled output change at snapshot time + voltage switch + fixed-step settling: events and samples reproduced |
| C10 | R5 | pass: clone survives the original, original advanced, clone restored = state at snapshot (result equal) |
| C11 | R5 | pass: two restores from one snapshot give identical runs, size unchanged |
| C12 | R6 | pass: callgrind (Docker `rust:1.100-slim-bookworm`, copy in container) total Ir branch/Base: rc_ladder_10 0.992, rc_ladder_100 0.992, diode_chain_20 0.994, mos_bank_4 0.996, mos_bank_32 0.999; sum 2 125 595 892 / 2 130 634 912 = 0.998 (limit 1.02) |
| C13 | R6 | pass: `step029_c13` asserts median of 5 < 1 ms; measured `bench_mos_bank_32` at 35 us: median 2.7 us, size 18 310 B |
| C14 | R1 | pass: B source turning NaN at 0.5 ms: `E0353: advance_to: simulation failed at t=<last accepted>: <Circuit::run message>`, `Error::Solver`; restore to earlier snapshot reproduces the samples |

Also: no-op for `t` = current time (no sample), E0354 (after stop, NaN),
`size_bytes` grows with the circuit, doc test of `size_bytes`, doc
coverage test `step029_every_code_has_an_explain_text` (positive + negative).

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (`e6175cb`) | 1277 passed, 0 failed, 8 ignored (Base 1256 + 21 new) |
| `cargo test --release -p lohuwika-core --test stepwise` (`31aaf92`) | `test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out` |
| `cargo test --release -p lohuwika-core --test golden` | `test result: ok. 3 passed; 0 failed; 0 ignored` |
| `cargo fmt --all --check` | pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker) | pass |
| `cargo deny check` | `advisories ok, bans ok, licenses ok, sources ok` |

Only change after `e6175cb`: `f64::exp` -> `lohuwika_math::exp` in one test
line (clippy); stepwise tests rerun.

## Timing (wall, release, machine shared with other agents, load 10 to 36)

`bench_circuits <case> 7`, median of 3 invocations (each a median of 7 runs), ms, Base / branch:
rc_ladder_100 10.82 / 10.67 (0.986), diode_chain_20 1.80 / 1.88 (1.044),
mos_bank_4 21.07 / 21.81 (1.036), mos_bank_32 99.77 / 100.32 (1.006).
Rerun 5 x 15 runs: diode_chain_20 1.018, mos_bank_4 1.046. Instructions are
0.2 to 0.8 % lower (C12); `Engine::step_with` (hot, unchanged source) is
31113 -> 30960 bytes after fat LTO: code layout, not more work. No speed
claim; no slowdown by instruction count.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-14 | `Transient::new()` + `start(&mut self, &circuit, &settings)` instead of a constructor | E0352 needs a not-started state |
| 2026-12-14 | Snapshot keeps the sample count, not the samples; restore truncates; a transient with fewer samples keeps its own | O(1) in run length: shooting (#030) snapshots every period |
| 2026-12-14 | E0354 added (target after `stop`, NaN) | loop limit and restart logic use `stop`; a target after it cannot run |
| 2026-12-14 | E0352 text per method (`<method> called before start`) | same code for snapshot, restore, result |
| 2026-12-14 | "Current time" of E0350 = last `advance_to` target, not the solver time | after a switch the solver point lies one re-solve step (1e-9 max step) past the target; repeating the target must not fail |
| 2026-12-14 | Circuit identity: id per `Circuit` object (process counter) + unknown, device, junction counts | address reuse after drop and changed circuits must be rejected |
| 2026-12-14 | Snapshot holds the linear solver (factors, pivot order, plan) and the stamp pattern; MNA matrix zeroed on restore | reused or rebuilt LU must give the same bits; matrix content does not carry over |
| 2026-12-14 | Piece end before `stop` = extra breakpoint list in the run, in the snapshot | R3 as in the ticket assumption; restore forgets later piece ends |

## Deviations

- C4 is a unit test in `transient.rs`, not in `tests/stepwise.rs`: it needs private state.
- C14 uses a failing (NaN) B source, not a singular matrix: same E0353 path.
- New file `stepwise.rs`; small `heap_bytes` helpers in `linear_solver.rs`,
  `sparse_lu.rs`, `sparse_plan.rs` (for `size_bytes`).
- Step log (`Settings::steplog`) is not rewound by restore; LTE diagnostics
  print only from `Circuit::run`.
- `set_level` (SIL-01) not done (out of scope); noted in TASKS ENG-11.

## Test changes

None. No golden data change.

## Not verified, open points

- Windows, macOS: CI only. Wall-time comparison noisy (shared machine).
- No decision for Henry needed.

# 010 - Summary

- Result: `lohuwika run --library <dir>` and `lohuwika library-test <dir> [--part <id>]`.
  All 34 reference tests pass, 8 parts SKIP (LoHuWiKa#011). R1 to R9 and C1 to C23 met,
  R8, C18 and C20 after Henry's two answers of 2026-12-15.
- Merged into: `dev`
- Version impact: Y
- Last complete progress: commit `28f5380`, `tickets/010-library-parts-in-engine/PROGRESS.md` (design)

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-15 | Module `crates/lohuwika-spice/src/parts/`, not lohuwika-core | Expression compiler is in spice, which depends on core |
| 2026-12-15 | Names lower case: `v(x1.n1)`, `s(x1.sig)` | Like all netlist names |
| 2026-12-15 | `primitive` part takes the element parameter name (`r` for `resistance`) | rd.md and C1 write `r=1k` |
| 2026-12-15 | More codes: E0209 not supported, E0210 bad value, E0211 value rejected by the engine | No fitting code in rd.md |
| 2026-12-15 | Explain texts in `docs/api/library.md`, not in `lohuwika-libcheck explain` | That table is for format codes; its tests fix the count |
| 2026-12-15 | `run`: any error in a library stops; `library-test`: other parts still run | No result from a broken library; C23 |
| 2026-12-15 | Engine: net alias, meter without leakage, settling switch, Early effect, retry of the operating point with smaller steps | Needed by shorts, `switch` 1 nA test, comparator, BJT tests, op-amp. Off without library parts |
| 2026-12-15 | Value that uses a parameter of a disabled feature is left out | SPEC: parameter is removed with its feature |
| 2026-12-15 | `generic_capacitor esr_step` with 100 uF, description corrected | Henry, option A ([decision](../../../decisions/closed/2026-12-15-010-capacitor-esr-test-value.md)) |
| 2026-12-15 | `generic_opamp` limits after the pole; new test `closed_loop_gain_10`, values from the closed-loop formula | Henry, option A ([decision](../../../decisions/closed/2026-12-15-010-opamp-limit-before-pole.md)); limited state: [LoHuWiKa#150](../../150-signal-state-limit/rd.md) |

## Rejected approaches

- Part as `.subckt` text: loses positions, other expression rules, no signals.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | on `e86e3db` (dev `9341b3d` merged): 123 test binaries, 1466 passed, 0 failed, 13 ignored. Later changes: only tickets, decisions, op-amp description |
| same command on `b42981c` (dev `49ac5be` with 146 merged), 2026-12-16 | 123 test binaries, 1476 passed, 0 failed, 13 ignored |
| `library-test library` | 34 passed, 0 failed, 8 parts skipped, 0 parts without test; exit 0 |
| `lohuwika-libcheck check --deny-warnings library/` | checked 35 files: 0 errors, 0 warnings |
| `cargo fmt --check`, `cargo deny check` | ok |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker), Linux and `--target x86_64-pc-windows-gnu` | 0 errors, 0 warnings |
| netlists of the repository, dev `9341b3d` against this branch | 94 netlists, output byte-identical (one with `--max-steps 200000`, too long otherwise) |
| Speed against `8c6a38c`, before the dev merges, median of 20 runs, release, base / new | buck 783 / 776 ms, emc 292 / 284 ms, led-pwm 53.7 / 51.3 ms (shared machine, noise some %) |

## Test changes

- TC-010-1: `generic_capacitor esr_step` sets 100 uF, description corrected; value and
  tolerance unchanged. Row in [TEST_CHANGES.md](../../../docs/TEST_CHANGES.md).

## Not verified, open points

- `generic_opamp` recovers slowly after overdrive: 188 us after 100 us, 17 ms after 100 ms, worst case
  measured 84 ms (calculation agrees): [LoHuWiKa#150](../../150-signal-state-limit/rd.md).
- `generic_ldo_regulator` also limits before its filter (5 us), without high gain in front: small effect, unchanged.
- Tests not run on Windows.
- `robust`, `test`, `report` have no `--library`.
- No temperature effect (`thermal` of the resistor), no MOSFET body effect: see limits in `docs/api/library.md`.
- Plain `S` switch of a netlist still ignores its control in `.op` (old behaviour): own ticket.

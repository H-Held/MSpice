# 010 - Summary

- Result: `lohuwika run --library <dir>` and `lohuwika library-test <dir> [--part <id>]`.
  32 of 33 reference tests pass. **R8, C18 and C20 not met**: `generic_capacitor esr_step`
  fails, its expected value is wrong (decision open). 8 parts SKIP (LoHuWiKa#011).
- Merged into: -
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
| 2026-12-15 | `library_reference_tests` pins the one open failure with its exact text | Visible, and any other failure or a change fails the test |

## Rejected approaches

- Part as `.subckt` text: loses positions, other expression rules, no signals.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | after merging dev `b75dfe9`: 121 test binaries, 1436 passed, 0 failed, 10 ignored |
| `library-test library` | 32 passed, 1 failed, 8 parts skipped, 0 parts without test |
| `lohuwika-libcheck check --deny-warnings library/` | checked 35 files: 0 errors, 0 warnings |
| `cargo fmt --check`, `cargo deny check` | ok |
| `cargo clippy ... -D warnings` (merged), local Rust 1.97 | 2 kinds of findings in old code (`libformat/part/params.rs`, `layout/dc/mod.rs`), none in new code |
| before the merge: 93 netlists of the repository, base `8c6a38c` against new | output byte-identical (one stops at the 60 s limit in both) |
| Speed, median of 20 runs, release, base / new | buck 783 / 776 ms, emc 292 / 284 ms, led-pwm 53.7 / 51.3 ms (shared machine, noise some %) |

## Test changes

- TC-010-1: `generic_capacitor esr_step` sets 100 uF, description corrected; value and
  tolerance unchanged. Row in [TEST_CHANGES.md](../../docs/TEST_CHANGES.md).

## Not verified, open points

- [esr_step value](../../decisions/closed/2026-12-15-010-capacitor-esr-test-value.md): 29.5 mV is right, test says 20 mV.
- [Op-amp model](../../decisions/closed/2026-12-15-010-opamp-limit-before-pole.md): too slow in `.tran`, its test is `.op` only.
- Windows and CI toolchain (1.100.0) not run.
- `robust`, `test`, `report` have no `--library`.
- No temperature effect (`thermal` of the resistor), no MOSFET body effect: see limits in `docs/api/library.md`.
- Plain `S` switch of a netlist still ignores its control in `.op` (old behaviour): own ticket.

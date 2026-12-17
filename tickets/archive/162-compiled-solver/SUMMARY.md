# 162 - Summary

- Result: done. `lohuwika run` compiles every supported circuit to machine code (x86-64;
  other systems and systems without executable memory: the same plan as a table). No option,
  no compiler. Code of the reference branch (Lucas, `bd9c713`), merged with `dev` in `4fe8370`.
- Own changes on top of the reference:
  - warnings of 151 also from the compiled path, also after a failed run
    (`Circuit::run_table_with_warning`);
  - `--power` (106) kept around the table path; load and pin drivers fall back ("pin drivers");
  - `table_file.rs` uses `cores.rs` (161) instead of its own copy;
  - `run --fixed-step` and other settings now give their reason in `--timing` (`6d07e59`);
  - unsafe code hardened after the independent review (`9292098`, P1 to P4);
  - test `compiled_fallback.rs` (C9).
- Also fixes 175 in passing: `-o` is written after the run into the existing file: mode
  600 and a hard link stay (dev before: 644, 1 link), Ctrl+C leaves the old file and no part
  file. 175 still adds tests and the doc of R2.
- Merged into: `dev`
- Version impact: Y
- Last complete progress: none, work done in one session.
- Base commit: `7ae4f29` (lock).

## eval.md checks

| # | Result |
|---|---|
| C1 | pass: 50 of 50 `machine code`, `fallback` null (Linux) |
| C2 | pass: the same in `ubuntu:24.04` without `cc`, `gcc`, `clang`, `ld`, `as` (binary built in `rust:1.100`) |
| C3 | pass: full test run, `engine-golden/` unchanged; one test change TC-162-1 (tests removed with `stream_rows`, same checks in `table_file.rs`) |
| C4 | pass: SHA-256 equal for default, `LOHUWIKA_CODE=table`, `LOHUWIKA_SIMD=base`, `--threads 1`, `4`, auto: 50 of 50 |
| C5 | pass: `v -= m[a] * m[b]` changed to `v = m[a] * m[b] - v` in the table: `machine_code_and_table_give_the_same_bits` fails (reverted) |
| C6 | pass: 48 netlists without `smps_l1`, `smps_l2`, old engine on the new time points (`--same-times`, branch `--check-old-engine`): worst ratio 1.0046. The tool also flags 4 netlists by its absolute limit nRMS 1e-3 (`lc_l2`, `lc_s1`, `osc_l2`, `timer_l1`); the old engine has the same error there (ratio 1.0000) |
| C7 | pass: `v(b)` of `rc_s1_twint` times 1.001: nRMS 3.19e-5 to 2.49e-4 against the reference, named per signal |
| C8 | pass (Linux, 5 runs, median): against `ee0ae70` long 9.07 (min 5.00), short 4.71; against `dev` `7ae4f29` long 3.14, short 2.02, none slower (min 1.23) |
| C9 | pass with the API: BJT with `vaf` > 0 gives `fallback` "Early effect" and the bits of the general solver (`tests/compiled_fallback.rs`). A netlist cannot set `vaf` (the import rejects it, on Base too). Netlists: `--fixed-step` ("fixed step"), `.options method=gear/euler` ("integration method"): 75 of 75 byte-identical to Base, stderr and exit included |
| C10 | pass: empty circuit and singular matrix: same text and exit code. Step limit: same code and exit, the time in the text differs (other steps) |
| C11 | pass: `prctl(PR_SET_MDWE, PR_MDWE_REFUSE_EXEC_GAIN)`: `solver` "table", exit 0, no message, CSV identical |
| C12 | pass: [review report](../../../docs/reviews/2026-12-17-162-unsafe.md), 21 sites, P1 to P4 fixed |

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (Linux, `9c2a89b`, with `dev` merged) | 1591 passed, 0 failed, 14 ignored |
| `cargo fmt --all --check` | pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker), Linux and `x86_64-pc-windows-gnu` | pass |
| suite50 tool `cargo test` | 7 passed |

## Planning time above 5000 unknowns

| Netlist | Unknowns (`--timing`, nodes) | `plan_s` | `solve_s` |
|---|---|---|---|
| RC grid 75 x 75 (generated) | 5625 | 0.84 | 1.74 |
| diode ladder, 6000 stages (generated) | 6001 | 0.54 | 0.95 |

## Test changes

- TC-162-1, see [TEST_CHANGES.md](../../../docs/TEST_CHANGES.md).

## Not verified

- Windows: speed and accuracy only measured by Lucas on the reference; CI runs the tests.
- AVX2 against SSE2 checked on this CPU only (Linux, x86-64).
- `smps_l1`, `smps_l2` accuracy (reference run too expensive, see 160).

## Released

- 163, 164, 165, 167, 176 ready (`Needs: 162`). 008 may start now.

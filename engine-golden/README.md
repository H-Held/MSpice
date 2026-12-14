# Golden data for the Rust core (phase R2)

Reference outputs of the C++ engine (`engine/`, commit `066eb8d` on branch `task/R3-core`,
which is `rust` at that point). The Rust port must reproduce them.

The C++ engine was removed in phase R4. Every path below that starts with `engine/` and the
generator in `gen/` refer to commit `759ab38`, the last commit that contains the C++ code:
check it out (`git worktree add ../lohuwika-cpp 759ab38`) to rebuild the generator, the C++
`lohuwika` or the C++ `lohuwika-libcheck` (for the ignored differential tests, environment
variables `LOHUWIKA_CPP` and `LOHUWIKA_LIBCHECK_CPP`). The CLI netlists now live in
`crates/lohuwika-cli/tests/data/cli/` and `crates/lohuwika-spice/tests/data/spice/`.

## Contents

| Path | Content |
|---|---|
| `gen/golden_gen.cpp` | Generator: every circuit of the C++ tests that simulates through `sim::Circuit`, plus a benchmark set. |
| `gen/CMakeLists.txt` | Builds the generator against `engine/` through `add_subdirectory` (engine not modified). |
| `cases/<name>.csv` | Waveforms: `time`, then `v(<node>)` for every node in `Result::nodes` (index 0 is ground, always 0), then `i(<name>)` for every probed current in `Result::currents`. Values `%.17g` (exact round trip). |
| `cases/<name>.stats.csv` | `key,value`: `samples`, `accepted`, `rejected`, `newton_iterations`, `matrix_reuses`, `switch_events`, `post_switch_skipped`, `sparse_symbolic_analyses`, `sparse_fallbacks`, `plan_builds`, `plan_fallbacks`, `backend`, `operating_point`. A case that throws has `error,<message>` instead. |
| `cli/<name>.csv`, `.stderr`, `.exit` | Output of the C++ command line tool `lohuwika run` on the netlists in `engine/tests/cli/` and `engine/tests/spice/basic.cir` (stdout, standard error, exit code). For the SPICE import agent. |

73 circuit cases (146 files). Circuits come from `sim_test.cpp`, `correctness_test.cpp`,
`models_test.cpp`, `solver_fix_test.cpp`, `trace_test.cpp` (same parameters and `Settings`
as the tests). Benchmark set: `bench_rc_ladder_{10,100}`, `bench_diode_chain_20`,
`bench_mos_bank_{4,32}`. Batched LU sizes of `apps/batch_bench` are matrices, not circuits;
they are not in this set.

Not included (not a `Circuit` simulation, or needs SPICE import / later work):
`behaviour_grad_test` (behavioural gradient checks, uses `behavioural_sources()`),
`describe_test` (JSON export, not a waveform), the `negative` checks of `solver_fix_test`
and `models_test` (exceptions, checked by the Rust unit tests), and every netlist-based test.

## Generating commands

Toolchain: MSYS2 UCRT64, `g++` 16.2.0 (Rev4), `cmake` 4.4.3, `ninja` 1.13.2, target
`x86_64-w64-mingw32`, Release build, Windows 11. The generator is deterministic: two runs give
byte-identical files.

```sh
export PATH=/c/msys64/ucrt64/bin:$PATH
cmake -S engine-golden/gen -B build/golden-gen -G Ninja -DCMAKE_BUILD_TYPE=Release
cmake --build build/golden-gen --target golden_gen
build/golden-gen/golden_gen.exe engine-golden/cases          # all cases
# CLI goldens (needs the C++ lohuwika binary, built from engine/ with LOHUWIKA_BUILD_TESTS=ON):
cmake -S engine -B build/engine -G Ninja -DCMAKE_BUILD_TYPE=Release
cmake --build build/engine --target lohuwika_cli
# Each netlist runs from its own directory with the basename on the command line (the paths
# in the messages are therefore basenames), output text normalised from CRLF to LF:
G=$PWD/engine-golden/cli
for d in engine/tests/cli engine/tests/spice; do
  for f in $d/*.cir; do
    case "$f" in *.cir) ;; *) continue ;; esac
    n=$(basename "$f" .cir)
    (cd "$d" && build/engine/lohuwika.exe run "$n.cir" > "$G/$n.csv" 2> "$G/$n.stderr"; echo $? > "$G/$n.exit")
  done
done
for f in engine-golden/cli/*.csv engine-golden/cli/*.stderr; do tr -d '\r' < "$f" > "$f.tmp" && mv "$f.tmp" "$f"; done
```

The CLI goldens are the stdout (`.csv`), standard error (`.stderr`) and exit code (`.exit`)
of `lohuwika run <netlist>` for `engine/tests/cli/*.cir` and `engine/tests/spice/basic.cir`.
The C++ tool writes CRLF on Windows (text-mode streams); the goldens store LF. A golden with a
non-zero exit code has no CSV content.

## Known issues recorded in the golden data

- `cli/basic.exit` is `1`. `engine/tests/spice/basic.cir` line 34 uses the placeholder
  `@INC@`, whose path variable the CLI does not set (`ReadOptions::path_vars` is empty in
  `lohuwika run`). The `.lib "lib.lib"` fixture (`engine/tests/spice/lib.lib`) now exists and no
  longer fails; the remaining errors are the placeholder ones and the features the import
  rejects (coupled inductors, JFET, `.subckt` parameters). The Rust side must keep this text.
- The include message contains the platform path separator (`@INC@\part.inc` on Windows, which
  the C++ tool printed); a Linux run prints `@INC@/part.inc`. The Rust comparison on Windows
  must match the Windows text.

## Platform

The data depends on the maths library (`exp`, `log`, `pow`). Checked on 2026-12-01 with
Rust 1.100.0; the C++ engine was built from commit `759ab38`:

| Platform | Rust | C++ |
|---|---|---|
| Windows GNU, MSYS2 UCRT64 linker | 73 of 73, error 0 | all 146 files identical |
| Windows GNU, linker from Strawberry Perl (GCC 13.2) | 71 of 73 | not tested |
| Linux, Debian 12, glibc 2.36 | 69 of 73 | same 4 cases differ; same value as Rust at the first differing sample of each; all `.stats.csv` files identical |

Cases that differ on Linux: `correctness_led_ladder1`, `correctness_led_ladder6`,
`solver_bjt_no_charge_params`, `solver_bjt_params_inverter`. Open question to Henry:
[decision](../decisions/closed/2026-12-01-001-golden-linux.md). Linker setup:
[docs/TESTING.md](../docs/TESTING.md#windows-gnu-linker).

## Tolerance for comparison

The Rust test compares each value with relative error 1e-9 (absolute 1e-12 for values that are
exactly zero in the reference); counts must be equal. Golden files are never regenerated to
make a Rust test pass. Since the C++ engine is gone, a reference value changes only through a
deliberate, documented change of the engine behaviour and with Henry's decision.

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
| `gen/CMakeLists.txt` | Builds the generator against `engine/` through `add_subdirectory` (engine not modified), with the maths routing. |
| `gen/math_override.cpp`, `gen/mathlib/` | Maths routing to `lohuwika-math` (LoHuWiKa#009). |
| `maths_check.csv` | 11 functions x 1000 inputs, result bits of the routed C++ maths (`function,x,y,result`, hex bits). |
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

Since LoHuWiKa#009 (2026-12-08) the generator and the C++ `lohuwika` compute every `exp`, `log`,
`log1p`, `pow`, `sin`, `cos`, `atan`, `tanh`, `sinh`, `cosh` and `cbrt` with `lohuwika-math`, the
same functions as the Rust engine. `gen/mathlib` builds `lohuwika-math` as a C ABI static
library; `gen/math_override.cpp` defines the C names and so replaces the system maths library
at link time; `gen/CMakeLists.txt` compiles with `-fno-builtin-<name>` for these 11 functions.
The engine sources of `759ab38` are not changed. Before the cases, `golden_gen` checks the
routing (each `std::` function must reach `gen/math_override.cpp`) and writes
`maths_check.csv` next to the output folder: 1000 inputs per function and their result bits.
`crates/lohuwika-math/tests/maths_check.rs` computes the same list with `lohuwika-math`. On any
mismatch `golden_gen` prints `maths mismatch: <function> <input> <cpp bits> <rust bits>`,
exits 1 and writes no case. `sqrt` stays the system function (correctly rounded by IEEE 754).

Toolchains:

| System | Compilers | Notes |
|---|---|---|
| Linux, Docker `rust:1.100-slim-bookworm` (Debian 12.15) | `g++` 12.2.0, `cmake` 3.25.1, `ninja` 1.11.1, `cargo` 1.100.1 | data in this folder come from here (2026-12-08) |
| Windows, MSYS2 UCRT64 | `g++` 16.2.0 (Rev6), `cmake` 4.4.4, `ninja` 1.13.2, `cargo` 1.100.0, Rust target `x86_64-pc-windows-gnu` | byte-identical files (ticket LoHuWiKa#009 R6, Henry, 2026-12-08) |

Also byte-identical on 2026-12-08: Arch Linux `g++` 16.2.1, and a MinGW cross build
(`x86_64-w64-mingw32-g++`) run under Wine 11.11. Wine is not a proof for Windows: its C runtime
takes `exp` and `pow` from musl.

```sh
# C++ engine of 759ab38 next to the checkout
git worktree add ../lohuwika-cpp 759ab38
# 1. lohuwika-math as a C ABI static library
#    (Windows: add --target x86_64-pc-windows-gnu; the .a is then under
#    target/x86_64-pc-windows-gnu/release/)
(cd engine-golden/gen/mathlib && cargo build --release --locked)
LIB=$PWD/engine-golden/gen/mathlib/target/release/liblohuwika_math_capi.a
# 2. generator and C++ lohuwika, both with the maths routing
cmake -S engine-golden/gen -B build/golden-gen -G Ninja -DCMAKE_BUILD_TYPE=Release \
  -DLOHUWIKA_ENGINE_DIR=$PWD/../lohuwika-cpp/engine -DLOHUWIKA_MATH_CAPI=$LIB
cmake --build build/golden-gen --target golden_gen lohuwika_cli
# 3. cases and maths_check.csv (written to engine-golden/)
build/golden-gen/golden_gen engine-golden/cases
# 4. CLI goldens: each netlist runs from its own directory with the basename on the command
#    line (the paths in the messages are therefore basenames), output text normalised from
#    CRLF to LF
B=$PWD/build/golden-gen/engine/lohuwika
G=$PWD/engine-golden/cli
for d in ../lohuwika-cpp/engine/tests/cli ../lohuwika-cpp/engine/tests/spice; do
  for f in $d/*.cir; do
    n=$(basename "$f" .cir)
    (cd "$d" && "$B" run "$n.cir" > "$G/$n.csv" 2> "$G/$n.stderr"; echo $? > "$G/$n.exit")
  done
done
for f in engine-golden/cli/*.csv engine-golden/cli/*.stderr; do tr -d '\r' < "$f" > "$f.tmp" && mv "$f.tmp" "$f"; done
```

On Windows the binaries end in `.exe`. Before 2026-12-08 the data came from MSYS2 UCRT64
(`g++` 16.2.0 Rev4, `cmake` 4.4.3, `ninja` 1.13.2) with the system maths library; see the
history of this file.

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

- LoHuWiKa#137 (TC-137-1): `models_switch`, `models_gate_driver_load`,
  `models_gate_driver_gate`, `models_switch_timing_fixed` come from the Rust engine since
  2026-12-13. Reason: `--fixed-step` settles after switch events with adaptive steps, so
  these 4 fixed-step cases get more samples. Henry's decision:
  [2026-12-11-119-switch-settling](../decisions/closed/2026-12-11-119-switch-settling.md).
  Old data: commit `4fc724a`. All other 69 cases unchanged.

## Platform

Since LoHuWiKa#009 the data no longer depend on the system maths library. Checked on
2026-12-08 (Rust 1.100, C++ engine of `759ab38`):

| Platform | Rust golden test | C++ generator |
|---|---|---|
| Linux, Debian 12, glibc 2.36 | 73 of 73, error 0 | source of the data |
| Windows GNU, MSYS2 UCRT64 linker | see ticket LoHuWiKa#009 (CI) | byte-identical to the data (Henry) |

Before LoHuWiKa#009 Linux gave 69 of 73 (Windows-made data with the UCRT maths):
[decision](../decisions/closed/2026-12-01-001-golden-linux.md). Linker setup:
[docs/TESTING.md](../docs/TESTING.md#windows-gnu-linker).

## Tolerance for comparison

The Rust test compares each value with relative error 1e-9 (absolute 1e-12 for values that are
exactly zero in the reference); counts must be equal. Golden files are never regenerated to
make a Rust test pass. Since the C++ engine is gone, a reference value changes only through a
deliberate, documented change of the engine behaviour and with Henry's decision.

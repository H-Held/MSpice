# Golden data for the Rust core (phase R2)

Reference outputs of the C++ engine (`engine/`, commit `066eb8d` on branch `task/R3-core`,
which is `rust` at that point). The Rust port must reproduce them.

## Contents

| Path | Content |
|---|---|
| `gen/golden_gen.cpp` | Generator: every circuit of the C++ tests that simulates through `sim::Circuit`, plus a benchmark set. |
| `gen/CMakeLists.txt` | Builds the generator against `engine/` through `add_subdirectory` (engine not modified). |
| `cases/<name>.csv` | Waveforms: `time`, then `v(<node>)` for every node in `Result::nodes` (index 0 is ground, always 0), then `i(<name>)` for every probed current in `Result::currents`. Values `%.17g` (exact round trip). |
| `cases/<name>.stats.csv` | `key,value`: `samples`, `accepted`, `rejected`, `newton_iterations`, `matrix_reuses`, `switch_events`, `post_switch_skipped`, `sparse_symbolic_analyses`, `sparse_fallbacks`, `plan_builds`, `plan_fallbacks`, `backend`, `operating_point`. A case that throws has `error,<message>` instead. |
| `cli/<name>.csv`, `.stderr`, `.exit` | Output of the C++ command line tool `mspice run` on the netlists in `engine/tests/cli/` and `engine/tests/spice/basic.cir` (stdout, standard error, exit code). For the SPICE import agent. |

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
# CLI goldens (needs the C++ mspice binary, built from engine/ with MSPICE_BUILD_TESTS=ON):
cmake -S engine -B build/engine -G Ninja -DCMAKE_BUILD_TYPE=Release
cmake --build build/engine --target mspice_cli
for f in engine/tests/cli/*.cir engine/tests/spice/basic.cir; do
  n=$(basename "$f" .cir)
  build/engine/mspice.exe run "$f" > engine-golden/cli/$n.csv 2> engine-golden/cli/$n.stderr
  echo $? > engine-golden/cli/$n.exit
done
```

Run `cli/` from the repository root as above; the netlist paths printed in the messages are
the paths given on the command line.

## Known issues recorded in the golden data

- `cli/basic.exit` is `1`: `engine/tests/spice/basic.cir` line 34 uses the placeholder
  `@inc@`, which needs a path variable the CLI does not set. This is the known missing fixture
  behind the failing ctest `spice_netlist_basic` (not related to the core). The Rust side must
  keep this error text until the fixture is fixed upstream.

## Tolerance for comparison

The Rust test compares each value with relative error 1e-9 (absolute 1e-12 for values that are
exactly zero in the reference); counts must be equal. Golden files are never regenerated to
make a Rust test pass; a change of a reference value needs a change of the C++ engine and a
new commit here.

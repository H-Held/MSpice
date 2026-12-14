# Rust migration plan

Branch: `rust`, merged into `dev` and `main` on 2026-11-30. Goal: replace the
C++ engine and the C++ library validator by Rust without losing correctness or
speed, then continue with [TASKS.md](TASKS.md) in Rust.

Status: the work of phases R0 to R4 is on `dev` and `main`; R5 has started.
Acceptance (LoHuWiKa#001) is open: the golden test fails on Linux, see the
[decision](../decisions/closed/2026-12-01-001-golden-linux.md). The last commit that contains
the C++ code is `759ab38`.

## Why

- One build tool (`cargo`) on Windows, Linux and macOS; no CMake/MSYS2 setup.
- Memory safety for parsers that read untrusted netlists and part files.
- WebAssembly build for a browser demo (roadmap stage 10) with little effort.
- Easier outside contributions.

Speed is not expected to improve from the language itself; it must not get
worse.

## Target layout

```
Cargo.toml                 workspace
crates/
  lohuwika-core/             circuit, MNA, solvers, devices, transient engine
  lohuwika-spice/            SPICE netlist lexer, parser, expressions, import
  lohuwika-cli/              binary `lohuwika`
  lohuwika-libformat/        library data model, TOML loading, validation
  lohuwika-libcheck/         binary `lohuwika-libcheck`
library/                   data, docs, tests (unchanged location)
engine-golden/             reference outputs of the C++ engine, benchmark comparison
```

## Phases and acceptance

| Phase | Content | Acceptance |
|---|---|---|
| R0 Setup | Cargo workspace, CI (fmt, clippy -D warnings, test on Windows/Linux), `cargo-deny` with a licence allowlist (MIT, Apache-2.0, BSD-2/3, ISC, Zlib, Unicode-3.0, MPL-2.0 for unmodified crates only) | CI green, `cargo deny check` green |
| R1 libcheck | Port `lohuwika-libcheck` | All existing fixtures in `library/tests` give byte-identical text and JSON output to the C++ tool; `check --deny-warnings library/` clean; all 58 codes have a negative test |
| R2 Golden data | Before porting the engine, generate reference outputs with the C++ engine: every C++ test circuit plus a benchmark set, as CSV with step counts and Newton iteration counts | Golden files committed under `engine-golden/` with the generating command |
| R3 Engine | Port core, SPICE import and CLI; sparse LU in Rust (own or `faer`); KLU not used | All C++ tests ported (positive and negative, same messages); waveforms match golden data within 1e-9 relative or the tolerance the original test used; benchmark median time no worse than C++ (same machine, release, `-C target-cpu` default) |
| R4 Switch | Remove `engine/` and the C++ libcheck, update READMEs, CI and THIRD_PARTY.md | Only Rust builds in CI; docs describe the Rust build |
| R5 Tasks | After the takeover (LoHuWiKa#002): continue with TASKS.md on `dev` in stage order | Per task as defined in TASKS.md |

If a phase cannot meet its acceptance, it stays open and is documented; the
C++ code remains the reference until R4.

## Result

| Phase | Status | Evidence |
|---|---|---|
| R0 | done | CI workflow `rust` (fmt, clippy `-D warnings`, test on Linux and Windows, `cargo deny`). |
| R1 | done | Differential test against the C++ tool: 386 runs over all fixtures, 0 differences in text and JSON output; every code has a negative test. Deviation decided by the maintainers: TOML syntax errors (`E0001`) give a clear message of their own instead of the toml++ text; the line is the same (checked against C++ over a corpus of 32 malformed files). |
| R2 | done | `engine-golden/`: 73 circuit cases and the CLI outputs, with the generating commands. |
| R3 | done | Every C++ test (every `add_test` of the former `engine/CMakeLists.txt`) has a Rust test; the 73 golden cases match bit for bit on Windows GNU with the MSYS2 UCRT64 linker (checked again on 2026-12-01; Linux: 69 of 73, same values as C++ on Linux); the CLI matches the C++ CLI on 126 runs (non-UTF-8 input is printed as U+FFFD instead of the raw byte). Speed ([BENCHMARK.md](../engine-golden/BENCHMARK.md)): Rust faster on every golden benchmark circuit and the CLI; in the batch micro-benchmark faster or within the run-to-run spread. KLU is not used. |
| R4 | done | `engine/`, `library/tools/libcheck/` and the CMake workflows removed; CI builds only Rust; READMEs, [ARCHITECTURE.md](ARCHITECTURE.md), THIRD_PARTY.md updated. |
| R5 | started | Tasks of [TASKS.md](TASKS.md). |

### Using the C++ reference after R4

The tests marked `#[ignore]` compare with C++ binaries. Build them from commit
`759ab38` (`git worktree add ../lohuwika-cpp 759ab38`, then the CMake commands of
`engine/README.md` and `library/README.md` in that checkout) and run:

```sh
LOHUWIKA_CPP=/path/to/lohuwika LOHUWIKA_LIBCHECK_CPP=/path/to/lohuwika-libcheck   cargo test --workspace -- --include-ignored
```

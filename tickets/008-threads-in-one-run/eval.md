# 008 - Several CPU cores inside one simulation - Eval

## Setup

Machine with at least 8 cores. Windows GNU: linker as in
[TESTING.md](../../docs/TESTING.md). New `CARGO_TARGET_DIR`.
`cargo build --release --locked -p lohuwika-cli -p lohuwika-core --example bench_circuits`.
Times: `bench_circuits -- <case> 7` gives the median in ms (third field) and the
checksum (last field).
Wall time reacts strongly to other programs (2026-12-02: factor 2 to 6 with
32 busy loops). Times only on an otherwise idle machine. Measure `threads` 0
and 1 alternately, 3 rounds; a round counts only when max / min of its 7 runs
is `<= 1.2`. Use the median of the valid rounds. The thread count is set as the branch documents it in
`bench_circuits.rs`.
"Temporary copy": copy of the branch outside the checkout. Delete it after the
check.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R6 | positive | unit test: `Settings::default().threads`; run of `bench_mos_bank_512` with `threads = 0`, read stats | `0`; stats `threads` equals `available_parallelism()` |
| C2 | R1, R6 | negative | `bench_rc_ladder_10` (`n < N_PAR`) with `threads = 0` and with `threads = 8`; `bench_mos_bank_512` with `threads = 1000` | stats `threads` `1` in both small runs; equal to the available cores in the large run |
| C3 | R2 | positive | `lohuwika run --threads 2 -o out.csv <golden netlist>`; `lohuwika --help` | exit 0, `out.csv` equal to Base output; help lists `--threads` |
| C4 | R2 | negative | `lohuwika run --threads 0 x.cir`, then `-1`, `abc` and no value | each exit 2, stderr exactly `lohuwika: error: option --threads needs a positive integer or 'auto'` and `Run 'lohuwika --help' for usage.`, no output file |
| C5 | R3 | positive | `bench_mos_bank_512` with `threads = 4` while watching CPU load | at least 3 cores busy during the run |
| C6 | R3 | negative | temporary copy: give one block a wrong index range, run the golden test | exit not 0 |
| C7 | R4 | positive | checksums of all 7 cases with `threads` 1, 2, 4, 0; golden and CLI golden test with `threads` 4 | all checksums of a case equal and equal to Base for the 5 old cases; tests pass as on Base |
| C8 | R4 | negative | temporary copy: sum the per-thread parts in finish order, checksums with `threads` 4, 10 runs | at least one checksum differs |
| C9 | R5 | positive | medians of the 2 new cases, `threads` 0 and 1 | `t(1) / t(0) >= 1.5` for both |
| C10 | R5 | positive | instruction count (callgrind, Linux) of the 5 old cases, `threads` 0 and 1 | `Ir(0) <= 1.01 * Ir(1)` for each |
| C11 | R5 | negative | temporary copy: force `N_PAR = 1`, instruction count of `bench_rc_ladder_10` | `Ir(0) > 1.01 * Ir(1)`, so C10 detects small cases being slowed down |
| C12 | R3 | negative | unit test: worker panics on purpose | `Error::Solver` with `worker thread failed` within 10 s, process still alive |
| C13 | R1b | positive | case whose elimination tree is one chain and `n >= N_PAR` (e.g. new `bench_rc_chain_2000`, one long RC line), `threads = 0` | stats `threads` `1`, no warning on stderr, checksum equal to `threads = 1` |
| C14 | R1b | negative | temporary copy: disable the dependency check, same case with `threads = 4` | stats `threads` > 1, so C13 detects a missing fallback |
| C15 | R7 | positive | netlist with `n >= N_PAR` and independent blocks (test fixture added by this ticket, e.g. 512 MOS bank), sidecar `[simulation] threads = 2`; run without `--threads`, then with `--threads 1` | stats `threads` `2`, then `1`; both outputs equal to the `threads = 1` output without sidecar |
| C16 | R7 | negative | sidecar `threads = 0`, then `-3`, then `"abc"` | each exit 2, stderr exactly `lohuwika: error: <file>:<line>: threads needs a positive integer or 'auto'` with real file and line, no output file |

## Required tests

- `cargo test --release --locked -p lohuwika-core --test golden`
- `cargo test --release --locked -p lohuwika-cli`
- `cargo clippy --workspace --all-targets --locked -- -D warnings`

## Done when

- All checks and required tests pass on Windows and Linux. Only files of
  "Affected areas" changed. Times and checksums in `PROGRESS.md`.

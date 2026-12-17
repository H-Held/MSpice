# 161 - Summary

- Result: done. R1 to R5 met; eval C1 to C10 pass (C9 after the push, see Tests).
- Merged into: `dev`
- Version impact: Y

## Change

- Base: reference branch `ticket/161-fast-output-and-solver-base--reference` (Lucas),
  merged on `dev` with 106 and 151. Steps: `--timing`, streamed CSV with `--threads`, no
  full matrix scans per factorization, junction charges kept between steps, MNA matrix as
  a list of its entries.
- Conflicts: `lib.rs` (warnings of 151, `--power` of 106, streamed CSV), `transient.rs`
  (coarse step warning). Streamed runs keep the engine warnings:
  `Circuit::run_rows_with_warning`, test `warnings_with_output_file`.
- `scripts/bench/suite50`: 50 netlists (same on the reference branches of 162, 164, 008),
  README, tool commands `same` and `speed` (R1, R2, R4).
- `crates/lohuwika-cli/src/cores.rs`: cores for `--threads auto` (R2), see Notes.
- Docs: CHANGELOG, `docs/TASKS.md` (ENG-20 measurement base), `docs/api/timing.md`.

## Tests

Base: `dev` at `c5633ed` (with 106). New: branch at `5bb83ef`.

| Check | Result |
|---|---|
| C1 / R1: CSV, stderr, exit of all 50 suite50 netlists, base against new | 50 of 50 byte-identical |
| R1: every `.cir` of the repository (golden cases, examples, malformed, repros), adaptive and `--fixed-step`, stdout and `-o` | 424 cases identical (`r2_step_limit.cir`: 3.7 GB CSV identical, 400 s base, 226 s new) |
| C2: changed digit | unit test `one_changed_digit_is_found` |
| C3 / R2: 5 netlists, `--threads` 1, 2, 4, 12, auto | one SHA-256 each |
| C4: `--threads 0` | exit 2, text of 008, no file |
| C5, C6 / R3: `--timing` | all keys of `docs/api/timing.md`; without it no JSON line, CSV equal |
| C7 / R4: `suite50 speed`, long class, median of 5 | geometric mean 2.93, minimum 1.63 (`cmos_l2`) |
| C8: base against base, 5 long netlists | 0.99, exit 1 |
| C10: folder does not exist | exit 1 in 4 ms, text of base |
| Disk full (`ulimit -f`), failure in the middle (`--max-steps`) | exit 1, text of base, no hang; new leaves no partial file |
| `cargo test --workspace --release --locked --no-fail-fast` | 1564 passed, 0 failed, 14 ignored |
| clippy (Rust 1.100, Docker), fmt, libcheck | pass |

Laptop on battery, base times above the class range of the README (7 to 26 s instead of
2.5 to 8 s); the factor is what counts.

## Notes

- `--threads auto` (`cores.rs`, from the reference branch of 162): `available_parallelism`
  (CPU sets and cgroup quota on Linux), on Windows also the affinity mask and the hard CPU
  limit of the job object. Windows code checked by `cargo check` and clippy 1.100 for
  `x86_64-pc-windows-gnu` and the Windows CI; a real job limit not tried.
- Disk full: the run goes on to its end, then exit 1 (5 s for `rc_l1_grid`).

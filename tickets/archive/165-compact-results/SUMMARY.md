# 165 - Summary

- Result: done. Rows stay in RAM while it is free (1 GiB kept for others, as in 162). Then
  blocks of about 1 MiB are packed without loss (`pack.rs`, method of `reference/pack.rs`) and
  appended to an unnamed temporary file; disk full: packed in RAM; no room at all: exit 1
  `out of memory for results at t = <t> s; use --save, --digits or --thin`. `run --format bin`
  writes `LHWKTAB2` (blocks of 4096 rows with FNV-1a checksum, end block with the row
  count); `convert` reads versions 1 and 2. `--digits`, `--save`/`.save`, `--thin`.
  `docs/api/table-file.md` with a Python reader (standard library only).
- Own decisions on top of rd.md:
  - the memory mapping of 162 is gone (rd decision "assumed"): ordinary file, no `unsafe`
    except the free RAM on Windows;
  - free RAM from the own cgroup (`/proc/self/cgroup`) and every parent, not only
    `/sys/fs/cgroup`: a systemd scope or batch job was killed at its limit before;
  - after one failed write to the temporary file no further writes (packed RAM only);
  - `--digits` without `--format bin`: exit 2 `option --digits needs --format bin`;
  - `--save` with an unknown signal: exit 1 `lohuwika: error: --save: unknown signal 'i(x)'`;
    `--save` wins over `.save`; names case-insensitive;
  - without `.meas` and library parts the table keeps only the saved columns (less RAM); with
    them all columns are kept and the choice is made at writing (R5: measurements see all);
  - `--thin` holds back at most 1000 rows before it writes one; works for CSV and bin.
- Merged into: `dev`
- Version impact: Y
- Last complete progress: none, work done in one session.
- Base commit: `a7f9753`; lock on `dev` `2017dfc`.

## eval.md checks

| # | Result |
|---|---|
| C1 | pass (Linux, cgroup `MemoryMax=2G`, no swap): `smps_l1` with stop 9.9 ms, 16 million rows (7.1 GB raw): exit 0, 111 s, process peak 970 MB (getrusage); file 2.52 GB; SHA-256 of `convert` equals the CSV of the run without limit (`612a0204…`); no temporary file left |
| C2 | pass (Docker `--memory=2g`, `--tmpfs /spill:size=100m`, `TMPDIR=/spill`): exit 1, `big.cir: error: out of memory for results at t = 1.813069e-3 s; use --save, --digits or --thin`, no temporary file, no output file |
| C3 | pass: 25 long circuits, packed size geometric mean 42.7 % of 8 bytes per value (24.6 to 62.8 %) |
| C4 | pass: unit tests `every_bit_comes_back_also_of_special_values`, `random_bits_cost_at_most_three_percent_more` (NaN with payload, infinity, `-0.0`, denormals, random bits; size at most 103 %) |
| C5 | pass: `run --format bin` then `convert` against direct CSV: 50 of 50 byte-identical; 25 version 1 files of `dev` `a7f9753`: `convert` of both binaries identical |
| C6 | pass: cut by one byte and one changed byte in a block length: exit 1, `table file is damaged or incomplete`, old output unchanged; unit test flips every byte of a block head |
| C7 | pass: `--digits 9`, raw values (Python reader): worst 9.3e-10 relative, time exact; `rc_l1` 18 %, `rc_s1` 51 % of the size with 17 digits |
| C8 | pass: `--digits 3`, `abc`, `18`: exit 2, exact text |
| C9 | pass: `.save v(out)` with `.meas tran vmax MAX v(in)`: CSV `time,v(out)`, `vmax` 1 V, `v(out)` equal to the full run |
| C10 | pass: `<file>:6: error: .save: unknown signal 'v(nope)'`, exit 1, old output unchanged |
| C11 | pass: `--thin 1e-4`, all old points interpolated on full bits (bin), worst error / limit: `smps_l1` 0.999 (53.8 % of the rows), `cmos_l1` 0.997 (47.3 %), `rc_l1` 0.987 (9.1 %); notice with both counts. Against 10-digit CSV the check fails at edges of `smps_l1` (times 1e-14 apart, rounded to 1e-15): use bin |
| C12 | pass: RC with one 10 ns pulse, `--thin 1e-2`: 36 of 10 217 rows, peak of `v(in)` and `v(out)` kept; without `--thin` 10 217 rows, equal to `dev` |
| C13 | pass (Linux, base `dev` `2f52635`, alternating, median of 11): geometric mean 0.997, sum of medians 22.73 s against 22.85 s. Single circuits 0.91 to 1.06, `rc_l3` 1.03 to 1.05 in repeats (its output phase varies 0.13 to 0.32 s between runs of the same binary) |
| C14 | pass: Python reader of the docs on `rc_s1` (2448 rows) and thinned `smps_l1` (196 593 rows): same values as `convert` |

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (Linux, `dev` `2f52635` merged) | 1644 passed, 0 failed, 14 ignored |
| `cargo test -p lohuwika-cli --test compact_results` | 7 passed |
| `cargo fmt --all --check` | pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker), Linux and `x86_64-pc-windows-gnu` | pass (after `e327fc8`) |
| `lohuwika-libcheck check --deny-warnings library/` | 39 files, clean |

## Test changes

- TC-165-1, see [TEST_CHANGES.md](../../../docs/TEST_CHANGES.md).

## Not verified

- Windows: temporary file with `FILE_FLAG_DELETE_ON_CLOSE`, free RAM by
  `GlobalMemoryStatusEx` (compiled and clippy clean, not run). Ctrl+C: Linux removes the
  name at creation; the killed run of C1 (first try) left no file.
- C1 in Docker: C1 ran in a systemd cgroup with the same limit; C2 ran in Docker.
- Packing on a second core (rd findings): not done, packing runs only when the RAM runs short.

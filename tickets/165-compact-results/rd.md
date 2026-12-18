# 165 - Results of long runs: less memory, less disk space

- Status: in-progress
- Difficulty: hard (lossless packing, file format, full disk)
- Task: ENG-20
- Requested by: Henry
- Locked by: DennisPockrandt (Claude Code)
- Base: dev
- Branch: ticket/165-compact-results
- Merge into: dev
- Needs: 162: `Table` and `run --format bin` on `dev`
- Related: 018, 019, 071, 166
- Decision: none
- Version impact: Y

## Goal

Long simulations must not die because the memory is full. Samples stay in RAM first. When
free RAM runs short they go to the disk. Henry (2026-12-17): this must need less disk space.
The user may ask for CSV or a small binary file, and can turn the binary file into CSV later.

## Findings

Measured 2026-12-16 on a Ryzen 9 9900X3D, Windows 11, release build, against `dev`
`ee0ae70`. Suite: `scripts/bench/suite50` (25 short and 25 long netlists), on the
reference branch. Its second independent review is not finished: factors are
intermediate values, measure again before quoting them.

Reference branch: `ticket/162-compiled-solver--reference` (`bd9c713`), files
`crates/lohuwika-core/src/sim/circuit/table.rs`, `spill.rs`, `crates/lohuwika-cli/src/table_file.rs`,
`docs/api/table-file.md`.

### What exists there

- `Table` keeps all samples in blocks of 1 MiB. Every 64 blocks it asks for the free RAM
  (container limit included) and keeps 1 GiB free for others. No fixed limit.
- If RAM runs short, new blocks are pages of temporary files of 256 MiB (memory mapping).
  The system writes them out when needed. The files vanish with the process, also after a crash.
- Test: 16.4 million rows, 7.1 GB. Container with 2 GB RAM: before, the process was killed.
  With this code it ends after 36 s with 2.1 GB peak.
- `run --format bin` and `convert`: binary table with all bits, turned into the same CSV as
  a direct run. `convert` needs about 150 MB for any size. 7.1 GB binary gives 10.3 GB CSV.
- Weak point: both temporary files and binary file hold 8 bytes per value, uncompressed.

### Packing, tried and measured

Trial program: [reference/pack.rs](reference/pack.rs). Checked bit by bit after unpacking.
Method, per block of 4096 rows and per column:

1. Predict the next value from the last three (quadratic, with the real time steps).
2. Read prediction and value as ordered integers, subtract. Close values give small numbers.
3. Zigzag (sign into the lowest bit), then 32 values share one bit width.

One core, 25 long circuits, size against 8 bytes per value (geometric mean):

| Digits kept | own packing | with byte planes and zstd level 1 |
|---|---|---|
| all bits (about 16 digits) | 43 % (25 to 63 %) | 37 % |
| 32 bits of mantissa (about 10 digits) | 16 % (7 to 32 %) | 13 % |
| 23 bits (about 7 digits, as 32-bit floats) | 9 % (5 to 18 %) | 7 % |

- Speed of the own packing: 610 to 1080 MB/s in, 390 to 510 MB/s out. The solver produces
  about 110 MB/s (op-amps) to 1100 MB/s (linear filters) on one core. So pack on a second core, and only blocks
  that leave the RAM or go to the file.
- zstd saves 3 to 6 points more but needs a C library. Own packing needs no dependency.
  Recommendation: own packing.
- The solver tolerance is 1e-4. 32 bits of mantissa are exact to 1e-10: invisible in
  every plot and measurement.
- Time must always stay exact. `-0.0` needs its own integer (first trial lost it).

### Thinning, tried and measured

Drop a point if a straight line between its neighbours misses no column by more than the
solver tolerance (`1e-4 * maximum + 1e-6`). 34 % of the rows stay (geometric mean, 2 to 97 %,
first 20 000 rows of each circuit). With 32-bit packing roughly 5 % of today's size
(estimate, not measured together). It removes points, so it must be a choice of the user.

### Not tried

- Save only chosen nodes. Large circuits have hundreds of columns, a user looks at a few. This is
  probably the largest saving of all. No `.save` directive exists yet.

## Requirements

- R1: Samples in RAM as long as free RAM allows. No fixed limit in the code.
- R2: Blocks that leave the RAM are packed without loss (all bits). Space on disk at most
  50 % of 8 bytes per value, geometric mean of the long class of suite50.
- R3: `run --format bin` writes the packed format, version `LHWKTAB2`. `convert` reads
  versions 1 and 2 and writes the same CSV as a direct run, byte by byte.
- R4: `--digits <n>` (6 to 17, default 17 = all bits) for `--format bin`: values rounded to at
  least n digits. Time always exact. The file header stores n.
- R5: `--save <list>` and netlist `.save v(a) i(L1)`: only these columns are kept and written.
  Measurements and checks on other signals still work.
- R6: `--thin <relative error>`: drops points as described above, off by default, notice on stderr
  with rows before and after. Peaks and edges stay.
- R7: Runs that fit into RAM and write CSV: wall time of the long class not more than 3 % slower than before.
- R8: The packed format is documented in `docs/api/table-file.md` with a short Python reader.

## Edge cases and errors

- Temporary disk full: continue in RAM while possible. If that fails too: exit 1,
  `error: out of memory for results at t = <time> s; use --save, --digits or --thin`.
  Never a crash without text.
- Temporary folder: `TMPDIR` / `TEMP`. On Linux `/var/tmp`, because `/tmp` is often in RAM.
- NaN, infinity, `-0.0`, denormal numbers: all bits kept at 17 digits.
- `.save` with an unknown signal: exit 1, file and line, `.save: unknown signal 'v(x)'`.
- `--digits 3`, `--digits abc`: exit 2, `lohuwika: error: option --digits needs a number from 6 to 17`.
- `--thin 0`, `--thin -1`: exit 2, `lohuwika: error: option --thin needs a relative error above 0 and below 1`.
- Damaged or cut file in `convert`: `table file is damaged or incomplete`, existing output unchanged.
- Ctrl+C: no temporary file stays.

## Affected areas

- `crates/lohuwika-core/src/sim/circuit/table.rs`, `spill.rs`, new `pack.rs`.
- `crates/lohuwika-cli/src/table_file.rs`, `lib.rs`; `.save` in `crates/lohuwika-spice/src/import/`.
- `docs/api/table-file.md`, `CHANGELOG.md`.

## Out of scope

- Change of the CSV format. Reading results in Studio (own ticket there).

## Decisions and assumptions

- 2026-12-17: RAM first, then disk, then CSV or binary on request (Lucas, 2026-12-16). Less disk
  space (Henry).
- 2026-12-17: packed temporary blocks replace the memory mapping: ordinary files, written and read
  in order. Simpler and no `unsafe` (assumed).
- 2026-12-17: may be split: first R1 to R4, then R5, then R6 (assumed).

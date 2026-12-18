# 166 - Summary

- Result: done except R8 (no `.step`, Monte Carlo or per-run cache in `lohuwika test` on
  `dev`: open point). `run --cache`, `--no-cache`, `--reuse <file.bin>`, `cache info|clear`,
  project file `[simulation]`. Key text compared completely; hash only in the file name.
- Own decisions on top of rd.md: see PROGRESS.md (key from netlist lines, program checksum
  as engine version, library files by checksum, extra project keys, `--power` off).
- Merged into: `dev`
- Version impact: Y
- Last complete progress: none, work done in one session.
- Base commit: `380b2ba` (165 branch); lock on `dev` `7e19b86`.

## eval.md checks

| # | Result |
|---|---|
| C1 | pass: 10 suite50 netlists (every fifth) and the 12 CLI test netlists: second run `cache: hit`, CSV, other stderr lines (warnings, measurements, errors) and exit code equal |
| C2 | pass: test `no_cache_folder_without_the_option` (also `--cache --no-cache` in both orders) |
| C3 | pass: resistor value, node name, model value, included file, stop time, `.options reltol`, `--fast=2`: `cache: miss, changed: <line>`, CSV equal to a run without cache (test). Library part (by hand, `--library` with `rc.cir` of the library tests): line added to `generic_capacitor.toml` gives `cache: miss, changed: repo/parts/generic_capacitor.toml f969ef6c9902c5d7` |
| C4 | pass: comment, spaces, inline comment, title, `--threads 1`, new `.meas`: hit, measurement equal to a new run (test) |
| C5 | pass: `--reuse old.bin`, CSV equal to a new run |
| C6 | pass: `lohuwika: error E1460: stored result does not fit: changed: R1 in out 2k`, exit 1, no output file |
| C7 | pass: version 1 file and thinned file: `lohuwika: error E1461: result file has no circuit information`, exit 1 |
| C8 | pass: one changed byte in a block: `W1460 cache entry damaged, simulated again`, correct CSV, entry stored again |
| C9 | pass: unit test `equal_file_names_never_give_another_result` (name function returns one name for all) |
| C10 | pass: 40 us RC run with the default limit: nothing stored |
| C11 | pass: limit 40 MB, four runs of 17 MB: two oldest removed; limit 1 kB in the test removes at once; `cache info`, `cache clear` |
| C12 | pass: folder mode 555: `lohuwika: warning W1461: cache not writable: Permission denied (os error 13)`, exit 0 |
| C13 | pass: `cache: off for co-simulation`, no folder |
| C14 | pass: 8 processes at once on `opamp_l2`: 8 equal CSV files, one entry, next run a hit |
| C15 | pass (median of 5, solver time of a hit against a run): `opamp_l2` 0.228 s against 0.797 s (29 %), `filt_l3` 0.830 s against 1.891 s (44 %) |
| C16 | pass: texts of R5 in the tests (`cache: stored`, `cache: hit, result of <date> UTC`, `cache: miss, changed: <line>`) |
| C17 | open: 062 (`.step`) is not on `dev`; the functions `Store::lookup` and `Store::store` take one run each and are ready for it |

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (Linux) | 1660 passed, 0 failed, 14 ignored |
| `cargo test -p lohuwika-cli --test cache` | 11 passed |
| `cargo fmt --all --check` | pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker), Linux and `x86_64-pc-windows-gnu` | pass (after `a487c48`) |
| Python reader of `docs/api/table-file.md` on a file with result text | same values as the CSV |

## Test changes

- none.

## Not verified

- Windows and macOS: cache folder, free disk (`GetDiskFreeSpaceExW`), rename over an open
  entry (compiled and clippy clean, not run).
- R8 / C17: after 062 and 063.

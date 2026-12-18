# 166 - Progress

- Base commit: `380b2ba` (`ticket/165-compact-results`, done, CI green); `dev` `7e19b86`
  (165 merged, lock) merged in.
- 2026-12-18: `2587115`: `cache.rs` (key text, store, lookup, limit, `cache info|clear`),
  `Settings::key_text` (struct taken apart without `..`), `Table::push_row`, offset 20 of
  `LHWKTAB2` = result text (key + counters as one JSON line, own FNV-1a checksum).
- Assumptions:
  - key from the logical netlist lines (`Line::orig`, includes expanded) and not from the
    circuit: `Circuit` holds closures (behavioural sources) and has no text form;
  - engine = version plus FNV-1a of the running program (no commit is compiled in; a rebuild
    must never take an old result);
  - library: every file below the `--lib` folders by checksum (more misses, never a wrong hit);
  - project file keys `cache_max_megabytes` and `cache_dir` (needed by C11 and the tests),
    `LOHUWIKA_CACHE_DIR` for the default folder;
  - `--power`: `cache: off for --power`, like co-simulation;
  - `--reuse` with `--cosim`, `--power` or without `.tran`: exit 1;
  - R9: entries that would load slower than the run at 300 MB/s are not stored.
- 2026-12-18: C1, C3 to C16 done (SUMMARY.md). C17 open: 062 not on `dev`.

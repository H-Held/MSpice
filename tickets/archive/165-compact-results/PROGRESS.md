# 165 - Progress

- Base commit: `a7f9753` (`dev`); lock on `dev` `2017dfc`. `dev` merged twice: `d5aecd0`
  (164, conflict in `table.rs`: fast-mode ladder and packed table kept both) and `2f52635`
  (183, conflict in `lib.rs`: `simulation_failed` used).
- 2026-12-18: `410dd54`: `pack.rs` (method of `reference/pack.rs`: quadratic prediction,
  ordered integers, zigzag, 32 values per width byte); `spill.rs` without memory mapping:
  `SpillFile` appends packed blocks to an unnamed file, no `unsafe` except the free RAM on
  Windows; `table.rs` blocks `Ram`, `File`, `Packed`, `blocks()`/`rows()` as `Cow`;
  `table_file.rs` writer with sinks (CSV, `LHWKTAB2`), `--thin`, `--save`, reader v1 + v2.
  `.save` in the import; `Circuit::run_table_keeping` keeps only saved columns when no
  measurement and no library part needs the others.
- Assumptions: `--digits` without `--format bin` is a usage error (`option --digits needs
  --format bin`); `--save` with an unknown signal is exit 1 like `.save`; `--save` wins over
  `.save`; `--thin` holds back at most 1000 rows before it writes one.
- Found while checking C1: the free RAM was read only from `/sys/fs/cgroup` (the root, right
  inside a container, wrong in a systemd scope or batch job): the process was killed at the
  limit. Now the own cgroup from `/proc/self/cgroup` and every parent.
- Found by the unit test: after a failed write the table still appended to the open file.
- Python reader of the docs: first version missed the 64-bit wrap of `key + residual`
  (values crossing zero); fixed, checked on `smps_l1` (196 593 rows) against `convert`.
- Test change: TC-165-1 (`spill.rs` tests of the mapped pages removed, `table.rs` test on the
  new blocks).
- 2026-12-18: C1 to C12, C14 done (results in SUMMARY.md). C1: 2 GB cgroup on Linux
  (`systemd-run --user --scope -p MemoryMax=2G -p MemorySwapMax=0`); C2: Docker
  `--memory=2g --tmpfs /spill:size=100m`.

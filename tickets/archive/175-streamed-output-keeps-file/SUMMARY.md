# 175 - Summary

- Result: R1 to R4 met by 162, which was merged first (rd.md, out of scope): `run -o`
  writes the table after the simulation with `File::create` in place again, no part file.
  175 adds the tests that pin this down and the documentation of R2. No change in `src/`.
- Merged into: `dev`
- Version impact: none (tests and `docs/api/transient.md`; Z planned)
- Last complete progress: none, work done in one session.
- Base commit: `10e805b` (lock on `dev`).

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-18 | R2: a failed simulation keeps the old content; a failed write leaves the state of Base (written so far) | Writing starts only after the simulation (162); in-place writing cannot keep the old content and the links at once |
| 2026-12-18 | Ctrl+C keeps the default signal action in `run` (no handler) | Nothing is written during the simulation, so no part file can stay |
| 2026-12-18 | Read-only folder with a writable existing `<file>`: written in place | Same as Base; documented, not changed |

## eval.md checks

| # | Result |
|---|---|
| C1 | pass: `output_file_keeps_mode_and_hard_links` (mode 600, 2 links, same inode, owner, group) |
| C2 | pass by the findings in rd.md (2026-12-17, `dev` after 161: mode 644, 1 link); not run again, 161's part file code is gone |
| C3 | pass: `failed_run_keeps_the_old_output_and_leaves_no_part_file` (step limit), as documented |
| C4 | pass: `interrupted_run_leaves_no_part_file` (SIGINT after 0.5 s, folder holds only netlist and old `out.csv`) |
| C5 | pass: no change in `src/`, the CSV equals `dev` `10e805b`; `file_equals_standard_output_for_every_thread_count` green. Byte-equal to 161 is not possible since 162 (other time steps, checked there) |

## Tests

| Command | Result |
|---|---|
| `cargo test -p lohuwika-cli --test stream_output` | 9 passed, 0 failed |
| `cargo test --workspace --release -- --skip speed_medium --skip speed_slow` | 1667 passed, 0 failed |

## Test changes

None (3 new tests: read-only file and symbolic link added to the edge cases).

## Not verified, open points

- Windows: attributes and ACL not checked by a test (the new tests are `cfg(unix)`);
  `File::create` keeps them as before 161.
- The read-only check is skipped when the user can write anyway (root).

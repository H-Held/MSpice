# 166 - Reuse stored results when nothing changed

- Status: in-progress
- Difficulty: hard (a wrong hit would be a wrong result)
- Task: none
- Requested by: Henry
- Locked by: DennisPockrandt (Claude Code)
- Base: dev
- Branch: ticket/166-reuse-results
- Merge into: dev
- Needs: 165: packed result file on `dev`
- Related: 031, 062, 063, 071, 113
- Decision: none
- Version impact: Y

## Goal

Henry (2026-12-17): a repeated simulation uses the old values again, from a chosen earlier run or
from a cache, if nothing in the simulated circuit changed. Useful for reports,
measurements, parameter sweeps, `lohuwika test` and reopening a project.

## Findings

Measured 2026-12-16 on a Ryzen 9 9900X3D, Windows 11, release build, against `dev`
`ee0ae70`. Suite: `scripts/bench/suite50` (25 short and 25 long netlists), on the
reference branch. Its second independent review is not finished: factors are
intermediate values, measure again before quoting them.

- The engine is deterministic: same input, same bits, for every thread count and SIMD
  level (50 of 50). So a stored result is exactly the result of a new run.
- Reading is not free. Packed values come back at about 450 MB/s on one core (165). The
  compiled solver produces 110 to 1100 MB/s. For small linear circuits with many rows reading
  is slower than simulating again. Unpacking on several cores helps. Large gain only where a step is expensive (large or
  strongly nonlinear circuits, 10 to 40 us per step) or when only measurements are needed.
- Short circuits run in 1 to 20 ms. Storing them costs more than it saves.
- So: store only runs whose solver time reached a limit, and store the values of `.meas` in
  the small header, so that a hit for unchanged measurements does not read the waveforms.
- 031 is something else: it reuses periods inside one run and is approximate. This ticket is
  exact.

### Suggested solution

1. **Key text.** Build one canonical text of everything that decides the result:
   - logical lines of the netlist after includes and after removing comments and extra spaces,
   - used library parts (their resolved values, not the file date),
   - all `Settings` after command line and netlist (stop, steps, tolerances, method, fast level),
   - name of the solver (`machine code` and `table` count as the same, the general solver not),
   - version and commit of the engine, version of the cache format.

   Not in it: thread count, output name and format, title line, `.meas`, `.check`, date.
2. **Hash** of this text is only the file name. The entry holds the whole text. On a hit the
   text is compared completely. So a hash collision cannot give a wrong result and no
   crypto crate is needed.
3. **Entry:** one file: header, key text, counters, warnings of the run, `.op` values, then the packed
   table of 165. Written under a temporary name and renamed at the end, so that two processes and a
   crash leave no half file.
4. **Hit:** warnings of the first run are printed again. Unchanged `.meas` come from the
   header, new or changed ones and `.check` are calculated from the stored waveforms.
5. **Limit:** total size, oldest use is deleted first.

## Requirements

- R1: `lohuwika run --cache`: looks for a stored result, else simulates and stores it. Switch per project in
  the sidecar file `<netlist stem>.lohuwika.toml`, `[simulation] cache = true`. `--no-cache` wins. Off by default.
- R2: `lohuwika run --reuse <file.bin>`: uses this earlier result file if its key fits, else error.
  For this the binary file of 165 stores the key text.
- R3: Output after a hit byte-identical to a new run: CSV, binary file, measurements, warnings, exit code.
- R4: Every change that can change a value gives a miss: part value, node, model, included file, library
  part, tolerance, stop time, step, fast level, engine version. Changed comments, spaces, title line,
  thread count and `.meas` lines give a hit.
- R5: One line on stderr: `cache: hit, result of <date>`, `cache: stored` or
  `cache: miss, changed: <first different line>` if an entry of the same netlist path exists.
- R6: Runs below 1 s solver time are not stored. Adjustable: `cache_min_seconds` in the sidecar.
- R7: Total size at most 2 GB or 10 % of the free disk, the smaller one. `lohuwika cache info` and
  `lohuwika cache clear`.
- R8: `.step` (062), Monte Carlo (063) and `lohuwika test` use the same functions per single run as soon
  as they exist. Only the changed steps are simulated.
- R9: Loading a hit takes at most half of the solver time (`solve_s`) it replaces, for `opamp_l2` and `filt_l3`,
  median of 5. A stored result that would load slower than the recorded `solve_s` is not stored.

## Edge cases and errors

- Co-simulation (`--cosim`), and any source that depends on time of day or on external files that are
  not in the key: never cached, notice `cache: off for co-simulation`.
- `--reuse` with a file of another circuit: exit 1,
  `error E1460: stored result does not fit: changed: <first different line>`, no output file.
- `--reuse` with a file without key text: exit 1, `error E1461: result file has no circuit information`.
- Damaged entry: treated as a miss, entry deleted, warning `W1460 cache entry damaged, simulated again`.
- Failed or interrupted run: not stored.
- Cache folder not writable: run succeeds, one warning `W1461 cache not writable: <reason>`.
- Two processes with the same circuit: both may calculate, one entry stays, no mixed file.
- Key text contains the netlist: the cache folder belongs to the user only (rights as the system's default
  user cache folder). Nothing leaves the machine. `docs` say so.

## Affected areas

- `crates/lohuwika-cli/src/`: new `cache.rs`, `lib.rs`, `table_file.rs`.
- `crates/lohuwika-spice/src/netlist/`: canonical text. `Settings`: a complete and stable text form; a new field
  without entry in it must not compile (destructure the struct without `..`).
- `docs/api/cache.md` (new), explain texts, `CHANGELOG.md`.

## Out of scope

- Cache inside one run (031). Sharing between machines. Continuing an old run with a later stop
  time: good follow-up, needs the final state in the entry (snapshot of 029).
- Cache of the machine code: translating costs at most 11 ms.

## Decisions and assumptions

- 2026-12-17: both ways, chosen file and automatic cache (Henry: "bestimmte" results or cached ones).
- 2026-12-17: off by default, because it writes circuits and large files into a folder of the user.
  Studio can switch it on (assumed).
- 2026-12-17: codes E1460 to E1469 and W1460 to W1469 (assumed, free on `dev` `8c036e0`).
- 2026-12-17: limits of R6, R7, R9 (assumed).

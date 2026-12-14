# 140 - KiCad DRC job installs KiCad 9 instead of 10

- Status: in-progress
- Difficulty: easy (runner image of one CI job)
- Task: none
- Requested by: DennisPockrandt (found by the first `kicad-drc` CI run, on 133)
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/140-kicad-drc-parallel-start (name from the first guess)
- Merge into: dev
- Needs: none
- Related: 107, 133
- Decision: none
- Version impact: none

## Goal

The `kicad-drc` CI job (active since 2026-12-13) passes on a fresh runner.
Its first run (ticket/133-cleanup, run 49270629164) failed all 4 tests
with "no DRC report". Cause: `ubuntu-latest` is Ubuntu 26.04, whose apt
reads `amd64v3` package lists; `ppa:kicad/kicad-10.0-releases` has `amd64`
only (10.0.9), so apt installed Ubuntu's `kicad 9.0.8+dfsg-1`. KiCad 9
cannot read the KiCad 10 boards. The `error 17: File exists` lines in
the output are noise (also for `~/.cache`, which exists).

## Requirements

- R1: The job runs on `ubuntu-24.04` (PPA has KiCad 10.0.9 there) and
  fails at once with `error: kicad-cli is not KiCad 10` if another
  version is installed.
- R2: Tests unchanged: same boards, same checks, no test removed or
  weakened.

## Edge cases and errors

- PPA without KiCad 10 for the runner: job red in the install step with
  the message above, not later with "no DRC report".

## Affected areas

- `.github/workflows/kicad-drc.yml` (protected: implements Henry's order
  of 2026-12-13, KiCad 10 DRC job).

## Out of scope

- Test code.

## Decisions and assumptions

- 2026-12-14: first guess (parallel start race) was wrong: locally 4 of 4
  pass with a fresh `HOME`, 3 runs. The CI log shows KiCad 9.0.8.
- 2026-12-14: workflow fix under Henry's order of 2026-12-13 (KiCad DRC
  job with KiCad 10); Henry is told by mail.

# 140 - KiCad DRC job installs KiCad 9 instead of 10 - Summary

- Base: `dev` abc6d13. Branch: `ticket/140-kicad-drc-parallel-start`.
- Change: `.github/workflows/kicad-drc.yml` only (`runs-on: ubuntu-24.04`,
  version check after the install). Trailer `Decision: Henry, 2026-12-13`
  (his order: KiCad DRC job with KiCad 10). Henry is told by mail.

## Cause

`ubuntu-latest` = Ubuntu 26.04: apt reads `amd64v3` lists, the KiCad 10
PPA has `amd64` only, so Ubuntu's `kicad 9.0.8+dfsg-1` came in. KiCad 9
writes no report for the KiCad 10 boards. The first guess (parallel start
of `kicad-cli`, branch name) was wrong: locally 4 of 4 pass with a fresh
`HOME`, 3 runs.

## Checks

| # | Result |
|---|---|
| C1 | pass: run 49271704694 (manual, branch): `kicad 10.0.9~ubuntu24.04.1`, `kicad-cli version` 10.0.9, `test result: ok. 4 passed; 0 failed` |
| C2 | pass: base run 49270629164 (ticket/133-cleanup): `kicad (9.0.8+dfsg-1)`, 4 failed |
| C3 | pass: check line with `9.0.8` gives `error: kicad-cli is not KiCad 10`, exit 1; with local 10.0.9 exit 0 |
| C4 | pass: `git diff abc6d13..HEAD -- crates/` empty |

## Open points

- None. Next PPA or runner change shows up at once in the install step.

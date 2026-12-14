# 140 - KiCad DRC job installs KiCad 9 instead of 10 - Eval

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `kicad-drc` CI job on the branch (manual start) | install step prints 10.x, 4 tests pass |
| C2 | R1 | negative | job log of run 49270629164 (base) | `kicad 9.0.8+dfsg-1` installed, 4 tests fail |
| C3 | R1 | negative | `kicad-cli version` = 9.x in the check line (local shell) | exit 1 with `error: kicad-cli is not KiCad 10` |
| C4 | R2 | negative | `git diff <base>..HEAD -- crates/` | empty |

## Required tests

- `kicad_drc` (ignored set) in the CI job.

## Done when

- All checks pass.

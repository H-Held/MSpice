# 077 - Release archives of LoHuWiKa with checksums - Eval

## Setup

Clean checkout on Linux and Windows.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `scripts/package.sh` | archive with the listed files exists in `dist/` |
| C2 | R1 | positive | `scripts/package.ps1` | zip with `lohuwika.exe` and listed files |
| C3 | R2 | positive | `sha256sum -c dist/SHA256SUMS` | `OK` for every archive |
| C4 | R2 | negative | change one byte of archive, check again | `FAILED` |
| C5 | R3 | positive | package twice from same commit | archives byte-identical |
| C6 | R4 | positive | unpack in empty folder, run commands | exit 0 both |
| C7 | R4 | negative | unpack, delete `library/`, run example that needs it (if any) | exact existing library error, no crash |
| C8 | - | negative | dirty working tree | exit 1, `package: working tree not clean`, `dist/` unchanged |
| C9 | - | negative | tag `v9.9.9` on HEAD | exit 1, `package: tag v9.9.9 does not match Cargo.toml ...` |
| C10 | R5 | positive | link check `docs/RELEASING.md` | valid |
| C11 | R5 | negative | temp copy with broken link | check fails |

## Required tests

- `all`

## Done when

- All checks pass on both systems.

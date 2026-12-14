# 077 - Release archives of LoHuWiKa with checksums

- Status: done
- Difficulty: medium (two OS, reproducible packing, checksums)
- Task: none
- Requested by: Henry
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/077-release-archives
- Merge into: dev
- Needs: none
- Related: 056 (Action downloads the Linux archive), 053 (installer later uses the same archives), studio#016, emu#018, 073
- Decision: none
- Version impact: Z

## Goal

0.1.0 ships per-repository downloads, no joint installer (Henry,
2026-12-09). LoHuWiKa needs archives that users and the Action (056) can
download and check.

## Requirements

- R1: `scripts/package.sh` (Linux) and `scripts/package.ps1` (Windows):
  build `--release --locked`, pack `lohuwika` / `lohuwika.exe`, `LICENSE`,
  `NOTICE` (if present), `THIRD_PARTY.md`, `README.md`, `CHANGELOG.md`,
  `examples/`, `library/` into
  `dist/lohuwika-<version>-x86_64-unknown-linux-gnu.tar.gz` or
  `dist/lohuwika-<version>-x86_64-pc-windows-msvc.zip`. Version from `Cargo.toml`.
- R2: `dist/SHA256SUMS` in `sha256sum` format; script appends or replaces
  the line of its own archive.
- R3: Same commit and toolchain give byte-identical archives (fixed file
  order, fixed time stamps from the commit time).
- R4: Unpacked archive runs `lohuwika --version` and `lohuwika run examples/rc-lowpass/circuit.cir` (if 059 merged) without other files.
- R5: Docs `docs/RELEASING.md`: how to build archives and upload them to a
  GitHub release (manual step by Henry or his AI on order).

## Edge cases and errors

- Uncommitted changes: script stops with `package: working tree not clean`, exit 1, nothing written.
- Version in `Cargo.toml` and tag differ (if `HEAD` is tagged): `package: tag v<t> does not match Cargo.toml <v>`, exit 1.

## Affected areas

- `scripts/package.sh`, `scripts/package.ps1` (new), `docs/RELEASING.md` (new), `.gitignore` (`dist/`).

## Out of scope

- CI wiring under `.github/` (protected; later with Henry's decision). Installer (053). Code signing.

## Decisions and assumptions

- 2026-12-09: x86_64 Linux and Windows only for 0.1.0 (assumed). macOS later.

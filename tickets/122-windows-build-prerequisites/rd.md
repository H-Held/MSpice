# 122 - Build from source on Windows: name the toolchain and linker it needs

- Status: in-progress
- Difficulty: easy (docs and one check in a script)
- Task: none
- Requested by: Lucas (ultrasonic board simulation of 2026-12-11)
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/122-windows-build-prerequisites
- Merge into: dev
- Needs: none
- Related: 053 (installer)
- Decision: none
- Version impact: none

## Goal

`README.md` asks only for "a stable Rust toolchain" on Windows. On a fresh
Windows 11 machine the build fails twice: with `stable-x86_64-pc-windows-gnu`
(`dlltool` missing) and with `stable-msvc` (no MSVC linker, workload
"Desktop development with C++" of Visual Studio Build Tools not installed).
A new user cannot see why.

## Requirements

- R1: `README.md` and `docs/GETTING_STARTED.md` (build section) name the
  supported Windows toolchain (`stable-x86_64-pc-windows-msvc`), the needed
  Build Tools workload, and one PowerShell command to check both.
- R2: The GNU toolchain is named as not supported (or its extra need,
  `dlltool` from MinGW-w64, if the team supports it; record which).
- R3: The doc test that checks commands in `GETTING_STARTED.md` (if any)
  stays green.

## Edge cases and errors

- ARM64 Windows: say "not tested" (assumed).

## Affected areas

- `README.md`, `docs/GETTING_STARTED.md`, `CONTRIBUTING.md` if it has a
  build section.

## Out of scope

- CI, installer (053), code.

## Decisions and assumptions

- 2026-12-11: seen on Windows 11 Home with rustup default `stable-gnu`.

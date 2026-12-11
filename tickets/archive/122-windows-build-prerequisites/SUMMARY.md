# 122 - Summary

## Result

- `docs/GETTING_STARTED.md` "From source": linker needs per system; Windows
  x86_64 needs `stable-x86_64-pc-windows-msvc` and Visual Studio Build Tools
  with "Desktop development with C++" (R1). Check blocks (`install`, not run
  by the doc test) for PowerShell (rustup toolchain, `vswhere` finds
  `Microsoft.VisualStudio.Component.VC.Tools.x86.x64`) and `sh` (rustup,
  `cc`); each line prints `ok:` or `missing: <what>`.
- `README.md` "Building": same needs in short, link to the check (R1).
- GNU toolchain named as not supported (needs `dlltool` from MinGW-w64, not
  in CI) (R2); Windows ARM64 "not tested".
- `CONTRIBUTING.md` has no build section: unchanged.

## Tests

- `docs_commands` passes (R3, C4); full workspace tests, fmt, Docker clippy
  pass.
- PowerShell check run with `pwsh` (Docker `mcr.microsoft.com/powershell`)
  and a fake `rustup`: no rustup and `gnu` print `missing: rustup with
  toolchain ...`, `msvc` prints `ok: toolchain msvc`; without `vswhere`
  `missing: Visual Studio Build Tools, workload ...` (C2 for the parts
  testable on Linux).
- `sh` check: `ok:` lines on Linux with rustup and `cc`, `missing:` lines in
  `debian:bookworm-slim`.
- Open: C1 (build on a Windows machine with the Build Tools) and the `ok:`
  branch of the `vswhere` line need a real Windows; CI `windows-latest`
  already builds with the MSVC toolchain.

## Decisions

- 2026-12-11: GNU toolchain "not supported" instead of documenting
  `dlltool`: CI and the release archives (`x86_64-pc-windows-msvc`) build
  only MSVC, so a GNU build is never tested.
- 2026-12-11: the check looks for the MSVC component
  `VC.Tools.x86.x64` through `vswhere` (shipped with every Visual Studio
  installer since 2017); it is part of the Build Tools workload and of the
  full Visual Studio "Desktop development with C++".
- 2026-12-11: an `sh install` block was added next to the PowerShell one:
  the doc test requires the same block list for both systems.

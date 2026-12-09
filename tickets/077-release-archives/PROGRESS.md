# 077 - Progress

Updated: 2026-12-09

## State

Done locally; next: CI, SUMMARY, merge.

Done:

- `scripts/package.sh` (Linux `.tar.gz`), `scripts/package.ps1` (Windows
  `.zip`), `dist/` in `.gitignore`, `docs/RELEASING.md`, CHANGELOG.
- `crates/mspice-cli/tests/package.rs`: runs the script of the running system
  (`package.sh` on Linux CI, `package.ps1` on Windows CI) in a scratch git
  repository; doc link checks. Link helper moved to `tests/support` (also
  used by the 056 test).

## Decisions and assumptions

- 2026-12-09: archive holds one top folder `mspice-<version>-<target>/` (the
  056 action takes the first file named `mspice`) (assumed).
- 2026-12-09: `examples/` and `library/` with tracked files only (`git
  ls-files`), so local or ignored files never ship.
- 2026-12-09: build with `--remap-path-prefix` for the source folder and the
  cargo home: the release profile keeps line tables (`debug = 1`), which
  held 54 local paths before; now none.
- 2026-12-09: test seam `MSPICE_PACKAGE_BINARY`: pack a given binary
  without cargo build (tests cannot call cargo inside cargo test).
- 2026-12-09: tag check only for tags `v<digit>...` on `HEAD`; other tags
  are ignored.
- 2026-12-09: zip time stamps = commit time in UTC; `.sh` files in the tar
  keep mode 755, all other files 644, binary 755.
- `mspice --version` still prints `0.1.0-dev` (fixed text in
  `mspice-core`); the archive name uses the Cargo version `0.1.0`. Version
  info is ticket 020.

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | 875 passed, 4 ignored |
| `cargo test -p mspice-cli --test package` | 7 passed (C1, C3 to C6, C8 to C11 on Linux) |
| real `scripts/package.sh` (full build) | archive ok, 0 local paths in the binary, `--version` and `run examples/ci/pass/rc.cir` exit 0 from the unpacked folder (C6) |
| `cargo clean -p mspice-cli`, package again | byte-identical archive (C5 with rebuild) |
| `package.ps1` in PowerShell 7 (Linux container, given binary) | zip with the same 312 files as the tar, twice byte-identical, dirty and tag checks exit 1, `SHA256SUMS` keeps the Linux line |
| `sha256sum -c` with one changed byte | FAILED (C4) |
| `cargo fmt --all --check`; clippy (Rust 1.100) Linux and `--target x86_64-pc-windows-gnu` | pass |
| `cargo deny check` | ok |

Manual negative check: tar without `--sort=name` (C1 order check fails),
old `SHA256SUMS` line not removed (C5 fails).

Not done here: C2 with a real MSVC build on Windows (Windows CI runs
`package.ps1` with the test binary; a full run needs a Windows machine).
C7: no example needs `library/` yet (059 not merged).

Windows CI run 48421488496 failed: `Get-FileHash` not found in Windows
PowerShell 5.1 started by `cargo test` (module path of PowerShell 7 on the
runner). Script and test now hash with .NET (`SHA256.ComputeHash`) and unpack
with `ZipFile.ExtractToDirectory`; no cmdlet of the Utility or Archive module
left that a customer setup could miss.

## Test changes

None (helper moved, tests unchanged).

## Open questions

None.

## Next step

Push, CI, SUMMARY, merge.

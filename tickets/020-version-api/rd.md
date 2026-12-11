# 020 - MSpice version and API version for compatibility checks

- Status: in-progress
- Difficulty: medium (CLI output, shared check code, spec text; existing `--version` output must stay)
- Task: INT-14
- Requested by: Henry
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/020-version-api
- Merge into: dev
- Needs: none
- Related: eda#005, eda#006, MSpice#021, studio#007, emu#003
- Decision: none
- Version impact: Y

## Goal

Other components (installer, `mspice-kicad`, Studio, emu) ask MSpice for its
version and API version and compare them. Rules:
[VERSIONING.md](../../docs/VERSIONING.md) ("API: clients send the API version
they expect; the server answers with its own; a different MAJOR is refused with
an error that names both"). MSpice never contains KiCad or fork code. It only
reports numbers.

## Requirements

- R1: `mspice --version --json` prints one JSON object and exit code 0: `name`
  (`mspice`), `version` (SemVer from `Cargo.toml`), `api` (`"MAJOR.MINOR"`),
  `protocol` (integer, the highest SIL-00 version supported, `0` while SIL-00 has no
  code), `library_format` (`"MAJOR.MINOR"`).
- R2: `mspice --version` without `--json` keeps its output `MSpice <version>`
  byte for byte.
- R3: Module `mspice_core::version` (new public items only): `VersionInfo`
  and `check_compat(client_name, client_version, expected_api) ->
  Result<(), CompatError>`. `expected_api` is `"MAJOR.MINOR"`. Compatible when
  MAJOR is equal and MSpice MINOR >= expected MINOR. While MAJOR is `0`, MINOR
  must be equal ([VERSIONING.md](../../docs/VERSIONING.md): before 1.0 a MINOR
  increase may break). `CompatError` text:
  `incompatible versions: <client> <client_version> needs MSpice api <expected_api>, found api <api> (MSpice <version>). Update MSpice or <client>.`
  Constant `RPC_INCOMPATIBLE = -32010` in the same module.
- R4: Spec of the JSON-RPC field in `docs/api/VERSION.md`: every response carries
  `"mspice_api": "MAJOR.MINOR"`, method `mspice.version` returns the object of
  R1, a request may carry `"expect_api": "MAJOR.MINOR"`. A different MAJOR gives
  error code `-32010` when `check_compat` fails, message as in R3. The spec has one valid and one invalid
  example. No server code: the JSON-RPC server comes with INT-14.
- R5: The same `api` value is in the README compatibility table
  (`README.md`), one place in code (`const API_VERSION`).

## Edge cases and errors

- `--json` alone (without `--version`): usage error exit code 2, text
  `mspice: error: unknown command '--json'` and the usage hint, as for other
  unknown commands.
- `--version --json extra`: usage error exit code 2, text from the CLI for
  unknown arguments (existing style).
- `check_compat` with an invalid version string: error `invalid version '<text>'`.

## Affected areas

- `crates/mspice-cli/src/lib.rs`, `crates/mspice-core/src/version.rs` (new),
  `docs/api/VERSION.md` (new), `README.md`.
- Existing test files unchanged. New tests only.

## Out of scope

- JSON-RPC server (INT-14). Protocol change of SIL-00. Version output of
  `mspice-libcheck`.

## Decisions and assumptions

- 2026-12-03: compatibility rule of R3: equal MAJOR, MINOR >= expected; equal
  MINOR while MAJOR is 0. (assumed, from VERSIONING.md)
- 2026-12-03: `api` starts at `"0.1"`. (assumed; before 1.0 a MINOR increase
  may break, see VERSIONING.md)
- 2026-12-03: error code `-32010` is in the JSON-RPC server range
  (`-32000` to `-32099`). (assumed)

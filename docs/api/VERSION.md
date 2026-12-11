# Version numbers and API compatibility

How other programs (installer, `mspice-kicad`, Studio, emulators) read the
MSpice version and check that they can work with it. Ticket: MSpice#020.
Rules for all version numbers: [VERSIONING.md](../VERSIONING.md).

## Command line

```sh
mspice --version          # MSpice 0.1.0 (a build of dev: MSpice 0.1.0-dev)
mspice --version --json   # one JSON line, exit code 0
```

```json
{"api":"0.1","library_format":"0.1","name":"mspice","protocol":0,"version":"0.1.0"}
```

| Field | Type | Meaning |
|---|---|---|
| `name` | string | always `mspice` |
| `version` | string | SemVer from `Cargo.toml` (`[workspace.package] version`), the only version source; `-dev` on `dev` (MSpice#115) |
| `api` | string | API version `MAJOR.MINOR` of the C ABI and the JSON-RPC API |
| `protocol` | integer | highest co-simulation protocol version (SIL-00) supported; `0` while SIL-00 has no code in MSpice |
| `library_format` | string | library format `MAJOR.MINOR` the library validator reads |

- Field order is not fixed. New fields may be added; clients ignore unknown
  fields.
- `mspice --version` without `--json` keeps its text `MSpice <version>`, with
  the same `<version>` as the JSON field.
- Other arguments after `--version` are a usage error (exit code 2).

## Compatibility rule

A client knows the API version it was built for (`expect_api`). MSpice
accepts it when:

- MAJOR is equal, and
- MSpice MINOR >= expected MINOR; while MAJOR is `0`, MINOR must be equal
  (before 1.0 a MINOR increase may break).

Otherwise the error text is:

```text
incompatible versions: <client> <client_version> needs MSpice api <expect_api>, found api <api> (MSpice <version>). Update MSpice or <client>.
```

A client version that is not SemVer, or an `expect_api` that is not
`MAJOR.MINOR`, gives `invalid version '<text>'`.

Rust: `mspice_core::version::check_compat(client, client_version, expect_api)`,
`VersionInfo::current()`, constants `API_VERSION`, `RPC_INCOMPATIBLE`.

## JSON-RPC

The JSON-RPC server comes with INT-14; this section fixes its version fields
now.

- Every response carries `"mspice_api": "MAJOR.MINOR"` next to `jsonrpc` and
  `id`, also error responses.
- Method `mspice.version`, no parameters: `result` is the object of
  `mspice --version --json`.
- Any request may carry `"expect_api": "MAJOR.MINOR"` and
  `"client": {"name": "<name>", "version": "<SemVer>"}`. MSpice runs the
  compatibility rule before the method. When it fails, the method does not
  run and the response is an error with code `-32010` and the text above as
  `message`. An invalid version text also gives `-32010`, message
  `invalid version '<text>'`.
- `expect_api` without `client`: the server uses name `client` and version
  `0.0.0` in the message.
- Requests without `expect_api` are not checked.

### Valid example

Request:

```json
{"jsonrpc": "2.0", "id": 1, "method": "mspice.version", "expect_api": "0.1", "client": {"name": "mspice-kicad", "version": "0.1.0"}}
```

Response:

```json
{"jsonrpc": "2.0", "id": 1, "mspice_api": "0.1", "result": {"name": "mspice", "version": "0.1.0", "api": "0.1", "protocol": 0, "library_format": "0.1"}}
```

### Invalid example

Request (client built for api 1.0):

```json
{"jsonrpc": "2.0", "id": 2, "method": "mspice.version", "expect_api": "1.0", "client": {"name": "mspice-kicad", "version": "1.2.0"}}
```

Response:

```json
{"jsonrpc": "2.0", "id": 2, "mspice_api": "0.1", "error": {"code": -32010, "message": "incompatible versions: mspice-kicad 1.2.0 needs MSpice api 1.0, found api 0.1 (MSpice 0.1.0). Update MSpice or mspice-kicad."}}
```

The examples show release 0.1.0; a build of `dev` reports `0.1.0-dev` in
the same places. A test (`crates/mspice-cli/tests/version.rs`) checks them
against the build with `-dev` removed: update them with each minor or major
release (a patch release changes only `Cargo.toml`).

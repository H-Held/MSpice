# 056 - Progress

Updated: 2026-12-09

## State

Done locally; next: CI, SUMMARY, merge. No file under `.github/` changed.

Done:

- `action.yml` (composite action, inputs `version`, `netlists`,
  `report-dir`, `binary`, output `failed`) calling `scripts/ci-action.sh`.
- `Dockerfile` (build stage `rust:1.100.0-slim-bookworm`, `--locked`; final
  `debian:bookworm-slim` with `mspice` and the licence files), `.dockerignore`.
- `examples/ci/`: `pass/rc.cir`, `fail/rc_slow.cir`, `github-workflow.yml`,
  `gitlab-ci.yml`, `selftest.sh`, README.
- `docs/ci.md`, README section, CHANGELOG.
- `crates/mspice-cli/tests/ci_action.rs`: link check of `docs/ci.md` (C8,
  C10, C11), files and inputs of the action, self-test of the script (Linux).

## Decisions and assumptions

- 2026-12-09: release URL `https://github.com/H-Held/MSpice/releases/download/v<version>/<asset>`
  (tags `vX.Y.Z` per WORKFLOW); `latest` from the GitHub API `releases/latest`.
  The archive layout comes with 077; the script takes the first file named
  `mspice` in the archive (assumed).
- 2026-12-09: test seam `MSPICE_RELEASE_URL` (base of the downloads, e.g. a
  `file://` copy with the same layout; `latest/VERSION` there gives the
  latest version). Used by `examples/ci/selftest.sh` for C3 and C4, so no
  web server and no real release are needed.
- 2026-12-09: the script also writes `<name>.csv` (`-o`) into the report
  directory, so the job log does not get the whole CSV (assumed; the ticket
  lists only the two reports).
- 2026-12-09: report name = netlist file name without extension; two
  netlists with the same name are an error (reports would overwrite each
  other) (assumed).
- 2026-12-09: the Linux x86_64 check only applies to downloads; with
  `binary` the user brings a binary for the runner (assumed).
- 2026-12-09: Docker image runs as root by default; docs show
  `--user "$(id -u):$(id -g)"` so files in the mounted folder belong to the
  user (a fixed non-root user cannot write into the mounted folder).
- 2026-12-09: self-test of the script runs in `cargo test` on Linux only:
  the action supports only Linux runners (ticket: Windows and macOS out of
  scope). Link checks run everywhere.

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | 868 passed, 4 ignored |
| `examples/ci/selftest.sh target/release/mspice` (C1 to C5, also in `cargo test`) | selftest ok |
| `docker build -t mspice .` (local: `--network=host`, DNS of this machine), `docker run ... run examples/ci/pass/rc.cir` | exit 0, CSV byte-identical to the local build (C6) |
| same with `examples/ci/fail/rc_slow.cir` | exit 3 (C7) |
| image size | 135 MB |
| `cargo fmt --all --check`; clippy (Rust 1.100) Linux and `--target x86_64-pc-windows-gnu` | pass |
| `cargo deny check` | ok |
| `git diff --name-only origin/dev -- .github` | empty (C9) |

Manual negative check of the self-test: checksum check switched off (C4
fails), failed counter not raised (C2 fails).

C3 against a real release: not possible before the first release (077);
done against a `file://` copy with the same layout, as the eval allows.

## Test changes

None.

## Open questions

None.

## Next step

Push, CI, SUMMARY, merge.

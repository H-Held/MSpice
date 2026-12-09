# 056 - GitHub Action and Docker image for circuit tests in CI

- Status: blocked
- Difficulty: medium (release download with checksum, composite action, Dockerfile)
- Task: none
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/056-ci-action-docker
- Merge into: dev
- Needs: 055 (`--report junit` on `dev`)
- Related: 053 (release assets and SHA-256), 073 (website links the action)
- Decision: none
- Version impact: Y

## Goal

Users test their circuits on every push without building MSpice. One
`uses:` line in a workflow, or one `docker run`.

## Requirements

- R1: `action.yml` in repo root (composite action). Inputs: `version`
  (default `latest`), `netlists` (glob, required), `report-dir` (default
  `mspice-reports`), `binary` (optional path, skips download). Output:
  `failed` (number of netlists with exit code not 0).
- R2: Download of release asset `mspice-<version>-x86_64-unknown-linux-gnu.tar.gz`
  plus `SHA256SUMS` from GitHub Releases of `H-Held/MSpice`; checksum checked
  before unpacking.
- R3: Runs `mspice run <netlist> --report junit <report-dir>/<name>.xml --report json <report-dir>/<name>.json`
  for every match. Step fails if any netlist failed; all netlists run anyway.
- R4: `Dockerfile` in repo root, multi-stage: build with pinned Rust 1.100.0
  and `--locked`, final image Debian slim with only `mspice`. Entry point
  `mspice`. `docker run --rm -v "$PWD:/w" -w /w mspice run rc.cir` works.
- R5: Docs `docs/ci.md`: workflow example for GitHub Actions, GitLab CI
  example with the Docker image, meaning of exit codes 0/1/2/3.
- R6: Self-test workflow example in `examples/ci/` (not under `.github/`)
  with one passing and one failing netlist.

## Edge cases and errors

- Checksum mismatch: step fails with `mspice-action: checksum mismatch for <asset>`, nothing executed.
- No netlist matches glob: step fails with `mspice-action: no netlist matches '<glob>'`.
- Version not found: step fails with `mspice-action: release <version> not found`.
- Runner not Linux x86_64: step fails with `mspice-action: only Linux x86_64 runners are supported`.

## Affected areas

- `action.yml`, `Dockerfile`, `.dockerignore` (new), `docs/ci.md` (new), `examples/ci/` (new), `README.md` (one section), `CHANGELOG.md`.

## Out of scope

- Files under `.github/` (protected). Publishing the image to a registry. Windows and macOS runners.

## Decisions and assumptions

- 2026-12-09: Linux x86_64 only for 0.1.0 (assumed): CI runners are mostly Linux.
- 2026-12-09: No registry push; users build the image or use the action (assumed). Registry needs a `.github/` workflow and Henry's decision.

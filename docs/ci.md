# Circuit tests in CI

Test your circuits on every push without building MSpice: the netlist holds
measurements and limits ([`.meas` and `.check`](api/measurements.md)),
MSpice runs it, and the CI job fails when a limit is missed. Results come as
JUnit XML and JSON ([report files](api/report.md)). Ticket: MSpice#056.

## Exit codes

| Code | Meaning | CI |
|---|---|---|
| 0 | run ok, all checks pass | green |
| 1 | netlist error or failed simulation | red (fix the netlist) |
| 2 | invalid command line | red (fix the call) |
| 3 | run ok, at least one `.check` failed | red (circuit misses its spec) |

## GitHub Actions

```yaml
- uses: actions/checkout@v4
- id: mspice
  uses: H-Held/MSpice@v0.1.0
  with:
    netlists: circuits/**/*.cir
- if: always()
  uses: actions/upload-artifact@v4
  with:
    name: mspice-reports
    path: mspice-reports
```

Full workflow: [examples/ci/github-workflow.yml](../examples/ci/github-workflow.yml).

| Input | Default | Meaning |
|---|---|---|
| `netlists` | required | glob, `**` allowed; several separated by spaces |
| `version` | `latest` | MSpice release to download, e.g. `0.1.0` |
| `report-dir` | `mspice-reports` | per netlist `<name>.xml` (JUnit), `<name>.json`, `<name>.csv` |
| `binary` | empty | path of an `mspice` binary; no download |

| Output | Meaning |
|---|---|
| `failed` | number of netlists with exit code not 0 |

- Downloads `mspice-<version>-x86_64-unknown-linux-gnu.tar.gz` and
  `SHA256SUMS` from the GitHub release `v<version>` and checks the SHA-256
  before unpacking. `latest`: the newest release (GitHub API).
- Runs `mspice run <netlist> -o <dir>/<name>.csv --report junit
  <dir>/<name>.xml --report json <dir>/<name>.json` for every netlist. All
  netlists run; the step fails if any failed.
- Linux x86_64 runners only (e.g. `ubuntu-latest`), unless `binary` is set.
- Two netlists with the same file name in different folders are an error
  (their reports would overwrite each other).

Errors of the step:

| Text | Cause |
|---|---|
| `mspice-action: no netlist matches '<glob>'` | glob matches no file |
| `mspice-action: release <version> not found` | no such release or asset |
| `mspice-action: checksum mismatch for <asset>` | download does not match `SHA256SUMS`; nothing is run |
| `mspice-action: only Linux x86_64 runners are supported` | other runner without `binary` |
| `mspice-action: two netlists named '<name>' (...)` | same file name twice |

Test the action script without GitHub: `examples/ci/selftest.sh
target/release/mspice` ([examples/ci/](../examples/ci/README.md)).

## Docker

```sh
docker build -t mspice .
docker run --rm --user "$(id -u):$(id -g)" -v "$PWD:/w" -w /w mspice run rc.cir
```

- [Dockerfile](../Dockerfile): build with Rust 1.100.0 and `--locked`, final
  image Debian slim with only `mspice` (entry point) and the licence files.
- The image is not published to a registry; build it yourself or push it to
  your own registry.

## GitLab CI

With the Docker image in your registry:
[examples/ci/gitlab-ci.yml](../examples/ci/gitlab-ci.yml). GitLab shows the
JUnit files under `artifacts:reports:junit` as test results.

## Other CI systems

Jenkins and others: run `mspice run <netlist> --report junit <file>` in any
Linux job (binary from the release archive or the Docker image) and point
the JUnit plugin at the XML files.

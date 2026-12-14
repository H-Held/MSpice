# CI examples (LoHuWiKa#056)

- `pass/rc.cir`: both checks pass, exit code 0.
- `fail/rc_slow.cir`: the rise time check fails on purpose, exit code 3.
- `github-workflow.yml`: workflow for your repository with the LoHuWiKa action.
- `gitlab-ci.yml`: GitLab CI job with the Docker image.
- `selftest.sh`: runs the action script on these netlists without GitHub
  (also used by `cargo test`, see `crates/lohuwika-cli/tests/ci_action.rs`).

Guide: [docs/ci.md](../../docs/ci.md).

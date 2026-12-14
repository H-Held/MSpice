# Contributing to LoHuWiKa

Thanks for taking the time. Issues, ideas and pull requests are all welcome.

## Before you start

- For larger changes, open an issue first so we can agree on the approach.
- Read the [design notes](docs/design/2026-11-27-lohuwika-design.md) and the
  [roadmap](docs/ROADMAP.md).
- Outside contributors: pull request into `dev`. Team members with write access
  and their AIs: tickets and direct merge into `dev`, see
  [docs/WORKFLOW.md](docs/WORKFLOW.md). Only Henry updates `main`.

## Rules for every change

1. **Tests.** Every feature or fix comes with a positive test (valid input,
   expected result) and a negative test (invalid input, exact expected error).
   Commands: [docs/TESTING.md](docs/TESTING.md). Test manipulation is forbidden.
2. **No foreign material we may not redistribute.** Do not add vendor SPICE
   models, copied datasheet text or figures, or code under GPL or other
   copyleft licences. If you are unsure, ask in the issue.
3. **Generic names.** Parts are named `generic_<function>` (for example
   `generic_rgb_led_addressable`). Real part numbers go only into the
   `compatible` field.
4. **English** for code, comments, documentation and commit messages.
5. **Commit messages** follow `area: short summary` (for example
   `engine: add tolerance sweep`), imperative mood, at most 72 characters in
   the first line.
6. **Caveman style** for new texts: short, complete, no filler. Exceptions:
   [docs/WORKFLOW.md](docs/WORKFLOW.md#caveman-style).
7. **Checks.** Before every commit, run from the repository root:

   ```sh
   cargo fmt --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   cargo deny check
   ```

   `cargo deny` is installed with `cargo install --locked cargo-deny`. New
   dependencies need a licence allowed in `deny.toml` and an entry in
   [THIRD_PARTY.md](THIRD_PARTY.md).

## Developer Certificate of Origin (DCO)

Every commit must be signed off:

```sh
git commit -s -m "library: add generic_fan_4pin"
```

This adds a line `Signed-off-by: Your Name <you@example.com>`. With it you
confirm the [Developer Certificate of Origin 1.1](https://developercertificate.org/):
that you wrote the change or have the right to submit it under the project's
licence. Pull requests without sign-off cannot be merged.

## Contributing part models as a company

You keep the credit: the `author` and `source` fields of a part name you and
the datasheet. Models are published under CC BY 4.0. A model can be marked as
vendor-verified once signatures are available (roadmap stage 5).

## Reporting security issues

See [SECURITY.md](SECURITY.md).

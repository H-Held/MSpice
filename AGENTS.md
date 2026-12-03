# Rules for AI agents working in this repository

Binding for every AI tool. Read before changing anything:

1. [docs/WORKFLOW.md](docs/WORKFLOW.md): branches, locks, progress, merge, tests, decisions
2. [docs/PRODUCT_PLAN.md](docs/PRODUCT_PLAN.md): parts, order, boundaries
3. [tickets/README.md](tickets/README.md), and [tickets/BOARD.md](tickets/BOARD.md) **on `dev`**
4. [docs/TESTING.md](docs/TESTING.md)
5. Background: [README.md](README.md), [design](docs/design/2026-11-27-mspice-design.md),
   [docs/ROADMAP.md](docs/ROADMAP.md), [docs/TASKS.md](docs/TASKS.md)

## Most important rules

Details and exceptions: WORKFLOW.md.

- **Caveman style** for chat **and** files: short, most important first, no
  filler. Never shorten facts, numbers, units, negations. Commands, paths and
  error messages verbatim. Not for legal texts, program output, expected test
  output, quotes, protocol fields. Full sentences for warnings, procedures,
  questions.
- **Lock first, then work.** Lock = `tickets/NNN-slug/LOCK.md` on `dev`. Only
  the holder releases it. Only Henry overrides.
- **Branch** `ticket/NNN-slug` from `dev`, merge back to `dev` yourself with
  `--no-ff`. Ticket fields `Base`, `Branch`, `Merge into` win.
- **`main` and tags:** only Henry, or his AI on his explicit order. Never
  force-push or delete permanent branches (`main`, `dev`, `rust`).
- **`rust` takes no new work.** It was merged into `dev` and `main` on
  2026-11-30. Start from `dev`.
- **Progress:** `PROGRESS.md` on the ticket branch. Push at least every 30
  minutes of active work. Short `SUMMARY.md` at merge.
- **Cleanup ticket every 5 merged tickets:** review, refactor, clean up code
  and tests, no behaviour change. Whoever merges the 5th ticket creates it from
  `tickets/_template/cleanup/`. Details: WORKFLOW.md, "Cleanup ticket".
- **Assume, record, continue.** Ask Henry only for important decisions, in
  `decisions/open/` on `dev`.
- **Protected files** (this file too): change only with Henry's order or a
  closed decision. List: WORKFLOW.md.
- **No secrets, private data, e-mail addresses or local user paths** in files.

## Every change

- Positive and negative tests for every feature or fix. Negative tests assert
  the exact error code and message.
- Never manipulate tests. Never loosen a test tolerance or acceptance threshold
  to make a test pass. If a threshold looks wrong, open a decision.
- No material we may not redistribute: no vendor SPICE models, no copied
  datasheet text or figures, no GPL/LGPL/AGPL code or dependencies (LGPL only
  as optional, dynamically linked, documented in THIRD_PARTY.md).
- Part ids are `generic_*`; real part numbers only in `compatible`.
- English for code, comments, docs and commit messages.
- Commits: `area: summary` (areas: engine, library, studio, docs, ci, repo,
  tickets), signed off with `git commit -s`.
- Update the status of the task in docs/TASKS.md in the same merge. Add an entry
  with version impact to CHANGELOG.md.

## Verification before claiming success

Run the full test suite of every component you touched and quote the summary
line. State what was not verified (for example: Linux build only in CI).

## Rust

The project was ported from C++ to Rust ([docs/RUST_MIGRATION.md](docs/RUST_MIGRATION.md));
the C++ code was removed in phase R4. The golden data in `engine-golden/` stays the
reference for engine results: never regenerate it from the Rust engine to make a test
pass. It was made on Windows (UCRT); 4 cases differ on Linux, also with the C++ engine
([decision](decisions/closed/2026-12-01-001-golden-linux.md)).

Workspace layout:

| Crate | Content |
|---|---|
| `mspice-core` | circuit, MNA, solvers, devices, transient engine |
| `mspice-spice` | SPICE lexer, parser, expressions, import |
| `mspice-cli` | binary `mspice` |
| `mspice-libformat` | library data model, TOML loading, validation |
| `mspice-libcheck` | binary `mspice-libcheck` |

Rules:

- Before every commit: all commands in [docs/TESTING.md](docs/TESTING.md). On
  Windows GNU, read the linker note there first.
- No `unsafe` outside clearly marked modules (solver kernels, C ABI); each
  `unsafe` block has a `// SAFETY:` comment.
- No panics on user input: parsers return errors with the stable diagnostic
  codes (`E0001`...), never `unwrap()` on data from files or the network.
- Errors carry file, line and column; every code has an `explain` text and a
  negative test.
- Numerics: no change of floating-point evaluation order in hot paths without
  comparing against the golden data; tolerances come from the original tests.
- Performance claims need a benchmark (median of at least 5 runs, release
  build, same machine as the reference) recorded in `SUMMARY.md`.
- Public API: documented with rustdoc examples that run as doc tests; the C
  ABI and JSON-RPC API follow [docs/VERSIONING.md](docs/VERSIONING.md).
- Dependencies: only licences allowed in `deny.toml`; each new crate is added
  to THIRD_PARTY.md with its licence.

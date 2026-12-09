# Release 0.1.0 plan

First joint release of MSpice, mspice-studio, mspice-emu and mspice-eda.
Scope and order: Henry, 2026-12-09. Tickets stay the source of truth; this
file only says which ones and in which order.

Links: [MSpice board](../tickets/BOARD.md) ·
[emu board](https://github.com/H-Held/mspice-emu/blob/dev/tickets/BOARD.md) ·
[studio board](https://github.com/H-Held/mspice-studio/blob/dev/tickets/BOARD.md) ·
[eda board](https://github.com/H-Held/mspice-eda/blob/mspice-eda/10.0-dev/mspice-eda/tickets/BOARD.md) ·
[product plan](PRODUCT_PLAN.md) · [versions](VERSIONING.md)

## Goal

- Product acceptance of [PRODUCT_PLAN.md](PRODUCT_PLAN.md#acceptance-of-the-whole-product):
  Studio opens the ESP32 example, starts MSpice and emu, shows waveforms,
  pins, UART. Values match a CLI run. Failure cases give exact errors.
- CI pack: `.meas`/`.check` with exit code 3, JSON and JUnit report, GitHub
  Action and Docker image.
- Main installer (MSpice + Studio, emu optional) with SHA-256.
- eda: fork builds with MSVC and reports its version.
- Website with downloads (GitHub Pages), screenshots, social preview images.

## Gates (Henry)

1. Legal question "Joint installer" in [OPEN_QUESTIONS.md](OPEN_QUESTIONS.md)
   settled. Blocks MSpice#053 and the release, not the other tickets.
2. D8 (first tag) decided as `v0.1.0` (Henry, 2026-12-09).
3. Henry merges `dev` → `main` and sets the tags. Nobody else.

## Tickets in 0.1.0

| Repo | Tickets |
|---|---|
| MSpice | 020, 029, 043, 050, 051, 052, 053, 054, 055, 056, 057, 058, 059, 073 |
| emu | 008, 010, 013, 014, 015, 016, 017, 018, 020 |
| studio | 004, 007, 008, 009, 010, 011, 013 |
| eda | 001, 005 |

Nice to have, if free: MSpice 003; emu 012 (protocol trace, helps debug
MSpice#057), emu 009; studio 003, 014.
Cleanup tickets (every 5 merges, WORKFLOW.md) come on top and go first.

Not in 0.1.0: all other open tickets (analyses 060–067, 068–072, 074, 075,
part chain 010–017, MCP 021–028, layout physics 033–049, studio 005, 006,
012, emu 019, eda 002–004, 006). They may be built in parallel and merged to
`dev`; they ship with 0.2.0 or later.

## Order (waves)

A ticket starts as soon as its `Needs` are on `dev`; waves only show the
earliest time. Critical path in **bold**.

| Wave | MSpice | emu | studio | eda |
|---|---|---|---|---|
| 1 now | **029**, 020, 043, 050, 051, 052, 054, 059 | **008** (finish), **020**, 013–017 | **004** | 001 |
| 2 | **057** (029), 055 (054) | 010 (MSpice#043, 008), 018 (008) | **007** (MSpice#020, 004), **008** (004) | 005 (001) |
| 3 | **058** (057, emu#020), 056 (055), 053 (emu#018, 020, gate 1), 073 | - | **009** (007, MSpice#057) | - |
| 4 | - | - | **010** (008, 009) → **011** (010, MSpice#058) → 013 (011) | - |
| 5 | release steps below | | | |

Who: Dennis decides with Henry who takes which lane. Expert tickets (029,
057) first, they are the longest path.

## Release steps

Henry's AI prepares, Henry approves each push to `main` and each tag.

1. **Freeze:** all 0.1.0 tickets `done`, CI green on `dev` in all repos. From
   here only fixes for 0.1.0 merge into `dev` until the tags.
2. **Versions:** `Cargo.toml` of MSpice, emu, studio to `0.1.0`
   (`Cargo.lock` updated with `--locked` builds still green). eda:
   version string `mspice-eda 0.1.0` from eda#005.
3. **Changelog:** `[Unreleased]` → `[0.1.0] - <date>` in every repo.
4. **Compatibility tables** in every README (VERSIONING.md): "mspice-studio
   0.1 works with MSpice 0.1 (api 1.x) and mspice-emu 0.1 (protocol 0.x)".
5. **Acceptance run:** studio#011 acceptance test on Linux CI and a manual
   Windows run; results in `docs/release/0.1.0-acceptance.md`.
6. **Merge `dev` → `main`** (Henry), per repo, `--no-ff`. State 2026-12-09:
   `main` is behind (MSpice 106, emu 88, studio 15, eda 8 commits) and has only
   its own merge commits; a trial merge (`git merge-tree`) was clean in all four.
7. **Tags** (Henry): `v0.1.0` on `main` of MSpice, emu, studio;
   `mspice-eda-v0.1.0` on `mspice-eda/10.0`.
8. **GitHub Releases:** assets per repo plus `SHA256SUMS`; MSpice: main
   installer and Linux tarball for the Action (056); emu: package of 018 with
   `esp32s3-demo.elf`.
9. **Website:** update `site/releases.json` (073), merge to `main`, Pages
   deploys. Henry switches Pages on once (Settings → Pages → GitHub Actions)
   and uploads the social preview images (Settings → Social preview).
10. **After:** `dev` gets `[Unreleased]` again; next plan `RELEASE_0.2.0.md`.

# Release 0.1.0 plan: simulator and CI

First release of LoHuWiKa, lohuwika-studio, lohuwika-emu and lohuwika-eda. Scope
and order: Henry, 2026-12-09. Next release: [RELEASE_0.2.0.md](RELEASE_0.2.0.md)
(firmware co-simulation, product acceptance, main installer). Tickets stay
the source of truth; this file says which ones and in which order.

Links: [LoHuWiKa board](../tickets/BOARD.md) ·
[emu board](https://github.com/H-Held/lohuwika-emu/blob/dev/tickets/BOARD.md) ·
[studio board](https://github.com/H-Held/lohuwika-studio/blob/dev/tickets/BOARD.md) ·
[eda board](https://github.com/H-Held/lohuwika-eda/blob/mspice-eda/10.0-dev/lohuwika-eda/tickets/BOARD.md) ·
[product plan](PRODUCT_PLAN.md) · [versions](VERSIONING.md)

## For agents: how to use this plan

1. Session start as in [WORKFLOW.md](WORKFLOW.md#session-start).
2. Pick order: open cleanup ticket first (WORKFLOW rule), then a `ready`
   ticket of the **open release** (0.1.0 until its tags exist, then 0.2.0)
   from the table below, critical path first, then any other `ready` ticket.
3. Each board has a section `## Releases` with the same lists.
4. Tickets of later releases may be built and merged any time; they only
   ship later.

## Goal

- Transient simulator CLI with `.op`, measurements and checks (`.meas`,
  `.check`, exit code 3), JSON and JUnit reports, GitHub Action and Docker
  image: circuits tested in CI.
- `lohuwika layout dc` and `field` (036, 046 done).
- Studio: run a netlist, edit it, see waveforms, version check.
- lohuwika-emu as standalone program with prebuilt package (018).
- lohuwika-eda: fork builds with MSVC and reports its version (tag only, no
  binary; fork installer eda#006 comes with 0.2.0).
- Per-repository downloads with SHA-256, getting started guide, website.
- **No joint installer.** Each part is its own download (Henry, 2026-12-09).

## Gates (Henry)

1. Separate downloads OK under the licences: Henry checks with the legal
   question "Joint installer" in [OPEN_QUESTIONS.md](OPEN_QUESTIONS.md). The
   joint installer itself waits for 0.2.0.
2. D8 decided: first tag `v0.1.0` (Henry, 2026-12-09).
3. Henry merges `dev` → `main` and sets the tags. Nobody else.

## Tickets in 0.1.0

| Repo | Must | Nice to have |
|---|---|---|
| LoHuWiKa | 020, 050, 051, 052, 054, 055, 056, 059, 061, 073, 076, 077 | 003, 068, 069, 075 |
| emu | 013, 014, 015, 016, 017, 018 | 012 |
| studio | 004, 007, 008, 013, 015, 016 | 014, 003 |
| eda | 001, 005 | - |

Cleanup tickets (every 5 merges, WORKFLOW.md) come on top and go first.

## Order (waves)

A ticket starts as soon as its `Needs` are on `dev`; waves show the earliest
time. Critical path in **bold**.

| Wave | LoHuWiKa | emu | studio | eda |
|---|---|---|---|---|
| 1 now | **054**, 020, 050, 051, 052, 059, 061, 076, 077 | 018, 013–017 | **004**, 016 | 001 |
| 2 | **055** (054) | - | **008** (004), 015 (004), 007 (004, LoHuWiKa#020) | 005 (001) |
| 3 | **056** (055), 073 | - | 013 (008, 015) | - |
| 4 | release steps below | | | |

Start 0.2.0 expert tickets (LoHuWiKa 029, then 057) in parallel now: they are
the longest path of the next release.

## Release steps

Henry's AI prepares, Henry approves each push to `main` and each tag.

1. **Freeze:** all "Must" tickets `done`, CI green on `dev` in all repos.
   Until the tags, only fixes for 0.1.0 merge into `dev`.
2. **Versions:** `Cargo.toml` of LoHuWiKa, emu, studio to `0.1.0`; eda version
   string `lohuwika-eda 0.1.0` (eda#005).
3. **Changelog:** `[Unreleased]` → `[0.1.0] - <date>` in every repo.
4. **Compatibility tables** in every README (VERSIONING.md): "lohuwika-studio
   0.1 works with LoHuWiKa 0.1 (api 1.x)".
5. **Check run:** getting started guide (076) on clean Windows and Linux
   machines with the archives; result in `docs/release/0.1.0-check.md`.
6. **Merge `dev` → `main`** (Henry), per repo, `--no-ff`. State 2026-12-09:
   `main` behind by LoHuWiKa 106, emu 88, studio 15, eda 8 commits, only its
   own merge commits; trial merge (`git merge-tree`) clean in all four.
7. **Tags** (Henry): `v0.1.0` on `main` of LoHuWiKa, emu, studio;
   `lohuwika-eda-v0.1.0` on `mspice-eda/10.0`.
8. **GitHub Releases:** archives and `SHA256SUMS` (077, studio#016,
   emu#018).
9. **Website:** fill `site/releases.json` (073; file, size, SHA-256 of
   every asset, from `SHA256SUMS` and `gh release view`), then
   `LOHUWIKA_SITE_WRITE=1 cargo test -p lohuwika-cli --test site` writes the
   table into `site/download.html`; commit both, merge to `main`, Pages
   deploys (`.github/workflows/pages.yml`). Henry switches Pages on once
   (Settings → Pages → GitHub Actions) and uploads the social preview
   images `site/img/social-<repo>.png` (Settings → Social preview).
10. **After:** `[Unreleased]` again on `dev`; open release becomes 0.2.0.

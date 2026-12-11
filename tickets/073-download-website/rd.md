# 073 - Product website with downloads on GitHub Pages

- Status: in-progress
- Difficulty: medium (static site, Pages workflow, links to releases)
- Task: none
- Requested by: Henry
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/073-website
- Merge into: dev
- Needs: none
- Related: 077, studio#016, emu#018 (0.1.0 assets), 053 (installer asset, 0.2.0), 059, studio#013 (screenshots), 056
- Decision: Henry, 2026-12-09 (website requested; `.github/` workflow allowed for this ticket)
- Version impact: Z

## Goal

Free download page for the whole product, hosted by GitHub Pages:
what it does, pictures, download with checksum, docs.

## Requirements

- R1: Static site in `site/` (plain HTML and CSS, no build tool or a single
  static generator binary pinned in the workflow). Pages: Home, Features,
  Download, Docs (links into repositories), Licence.
- R2: Download page lists the latest release of MSpice, mspice-studio,
  mspice-emu, mspice-eda: every asset (0.1.0: per-repository archives of
  077, studio#016, emu#018; main installer of 053 from 0.2.0) with version,
  size, SHA-256 and link to the GitHub release asset. Data from `site/releases.json`, updated by
  the release steps (not fetched at page load).
- R3: Workflow `.github/workflows/pages.yml`: deploys `site/` on push to
  `main` only, with `actions/deploy-pages` (pinned by commit SHA).
- R4: Social preview images `site/img/social-<repo>.png`, 1280 × 640, one per
  repository; Henry uploads them in repository settings.
- R5: Images from examples (059) and Studio screenshots (studio#013) when they
  exist; placeholders with alt text otherwise.
- R6: Licence page: MSpice Apache-2.0 + Commons Clause, emu GPL, eda GPLv3,
  parts CC BY 4.0, links to `LICENSE` files. Text "free to use, not for resale".
- R7: Lighthouse accessibility score ≥ 90, works without JavaScript.

## Edge cases and errors

- `releases.json` missing an entry: Download page shows `not released yet` for that part, no broken link.
- Link check in CI step of the workflow fails the deploy on a dead internal link.

## Affected areas

- `site/` (new), `.github/workflows/pages.yml` (new, protected file, decision above), `README.md` (link), `docs/RELEASE_0.1.0.md` (step to update `releases.json`).

## Out of scope

- Own domain (Henry decides later). Browser version of MSpice (excluded by Henry, 2026-12-09). Mass vendor models (excluded).
- Comparison table naming other products.

## Decisions and assumptions

- 2026-12-09: Site lives in MSpice repo, deploys from `main` (assumed).
- 2026-12-09: Pages must be switched on once by Henry: Settings → Pages → Source "GitHub Actions".

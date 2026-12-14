# 073 - Summary

- Result: done, except C8 (Lighthouse not run here, see open points).
  `site/` with Home, Features, Download, Docs, Licence and 404 (plain HTML and
  CSS, no JavaScript; R1, R7); download table from `site/releases.json` (R2);
  `.github/workflows/pages.yml`, only `main` and `workflow_dispatch`, actions
  pinned by SHA, site test before the deploy (R3); social images 1280 × 640
  (R4); example plots and a Studio placeholder (R5); licence page (R6);
  release steps in `docs/RELEASING.md` and `docs/RELEASE_0.1.0.md`.
- Merged into: `dev`
- Version impact: Z
- Base commit: `5733aa2`. Last complete progress: `PROGRESS.md` on the
  ticket branch (`5d9bc6b`), replaced by this summary.

## Decisions and assumptions

- 2026-12-11: no generator in the workflow. `site/download.html` holds the
  table between `<!-- releases:start -->` and `<!-- releases:end -->`; the
  test `download_page_matches_releases_json` fails when it is not generated
  from `releases.json`, and `LOHUWIKA_SITE_WRITE=1` writes it. Release step in
  `docs/RELEASING.md` and `docs/RELEASE_0.1.0.md`. So the deployed site is
  exactly the committed folder, and the page works without JavaScript.
- 2026-12-11: link check = the Rust test `site` (runs in the normal CI on
  every push and in `pages.yml` before the deploy). Internal links and
  images must exist; links into this repository
  (`https://github.com/H-Held/lohuwika/blob/main/<path>`) must name a file
  here; other `https://` links are not fetched (offline).
- 2026-12-11: `releases.json` lists the four parts; `"release": null` or a
  missing part shows `not released yet` without a link. No release exists
  yet in any of the four repositories, so all four show this.
- 2026-12-11: example images (R5): SVG plots of `rc-lowpass` and
  `buck-12v-to-5v`, made by `scripts/site_images.py` from the CSV of
  `lohuwika` (reproducible). Studio screenshots (studio#013) do not exist: a
  placeholder `div` with `role="img"` and `aria-label` (no broken image).
- 2026-12-11: social images 1280 × 640 by `scripts/site_images.py`
  (Pillow, Noto Sans or DejaVu Sans; OFL / free fonts).
- 2026-12-11: GitHub Pages path `/LoHuWiKa/`: all pages link relative; the
  404 page has `<base href="/LoHuWiKa/">` (it is served for any missing path)
  and no skip link (with `<base>`, `#main` would go to the home page).
- 2026-12-11: licence texts (R6): emu is GPL-2.0-or-later (`simavr/`
  GPL-3.0-or-later) as in its README; Studio also named (Apache-2.0 with
  Commons Clause). Links to `blob/main` for LoHuWiKa, `blob/dev` for studio and
  emu (their default branch), `blob/mspice-eda/10.0-dev` for eda.
- 2026-12-11: workflow pins `actions/checkout` like `rust.yml` (v4.3.1);
  configure-pages v6.0.0, upload-pages-artifact v5.0.0, deploy-pages v5.0.1
  by commit SHA.
- 2026-12-11: colours checked by hand against WCAG: all text ≥ 6.1:1
  (links 6.7:1, muted text 7.8:1).

## Rejected approaches

- Generator script in the workflow (Python or shell): the deployed site
  would differ from the committed folder, and local preview would need it.
- Fetching release data at page load: R2 forbids it, and it needs
  JavaScript.

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | 951 passed, 0 failed, 4 ignored (Linux; 9 new) |
| `cargo fmt --all --check` | pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, Rust 1.100 (Docker) | pass (after `strip_prefix` in the test) |
| CI of `ticket/073-website` (run 48756734306) | Linux, Windows, cargo deny green |
| local server, `/LoHuWiKa/` as on Pages, headless Chromium | 5 pages 200, `/LoHuWiKa/nope.html` 404; screenshots of Home, Features, Download checked |

Checks: C1 `c1_site_links_images_and_navigation` + local server; C2/C3
`c2_c3_release_rows_and_missing_parts`; C4
`c4_pages_workflow_only_on_main_and_pinned`; C5, C13, C14
`c5_c13_c14_dead_links_and_missing_images_fail`; C6/C11
`c6_c11_social_images_are_1280_by_640`; C7
`c7_licence_page_names_all_licences`; C9 no `<script>` (site check); C10
`c10_not_found_page_links_home`; C12 example plots on Home and Features
(Studio screenshots do not exist yet). C8: not run.

## Test changes

None.

## Open points

- C8: Lighthouse accessibility ≥ 90 on Home and Download: Henry runs it in
  Chrome (no Lighthouse download allowed in this session). Colours checked
  by hand (all ≥ 6.1:1).
- Henry: switch on Pages (Settings → Pages → GitHub Actions); upload the
  social images after the release; check the Commons Clause sentence on the
  licence page (draft).
- studio#013: replace the Studio placeholder with screenshots.

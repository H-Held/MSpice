# 073 - Progress

Updated: 2026-12-11 10:40 UTC

## State

Lock set. Base `5733aa2`. Site in `site/` (6 pages, CSS, images,
`releases.json`), `.github/workflows/pages.yml`, test
`crates/mspice-cli/tests/site.rs`, `scripts/site_images.py`, release steps
done. Lighthouse (C8) not run: `npx lighthouse` download not allowed here.

## Next step

Full test run, CI of the branch, SUMMARY, merge.

## Decisions and assumptions

- 2026-12-11: no generator in the workflow. `site/download.html` holds the
  table between `<!-- releases:start -->` and `<!-- releases:end -->`; the
  test `download_page_matches_releases_json` fails when it is not generated
  from `releases.json`, and `MSPICE_SITE_WRITE=1` writes it. Release step in
  `docs/RELEASING.md` and `docs/RELEASE_0.1.0.md`. So the deployed site is
  exactly the committed folder, and the page works without JavaScript.
- 2026-12-11: link check = the Rust test `site` (runs in the normal CI on
  every push and in `pages.yml` before the deploy). Internal links and
  images must exist; links into this repository
  (`https://github.com/H-Held/MSpice/blob/main/<path>`) must name a file
  here; other `https://` links are not fetched (offline).
- 2026-12-11: `releases.json` lists the four parts; `"release": null` or a
  missing part shows `not released yet` without a link. No release exists
  yet in any of the four repositories, so all four show this.
- 2026-12-11: example images (R5): SVG plots of `rc-lowpass` and
  `buck-12v-to-5v`, made by `scripts/site_images.py` from the CSV of
  `mspice` (reproducible). Studio screenshots (studio#013) do not exist: a
  placeholder `div` with `role="img"` and `aria-label` (no broken image).
- 2026-12-11: social images 1280 × 640 by `scripts/site_images.py`
  (Pillow, Noto Sans or DejaVu Sans; OFL / free fonts).
- 2026-12-11: GitHub Pages path `/MSpice/`: all pages link relative; the
  404 page has `<base href="/MSpice/">` (it is served for any missing path)
  and no skip link (with `<base>`, `#main` would go to the home page).
- 2026-12-11: licence texts (R6): emu is GPL-2.0-or-later (`simavr/`
  GPL-3.0-or-later) as in its README; Studio also named (Apache-2.0 with
  Commons Clause). Links to `blob/main` for MSpice, `blob/dev` for studio and
  emu (their default branch), `blob/mspice-eda/10.0-dev` for eda.
- 2026-12-11: workflow pins `actions/checkout` like `rust.yml` (v4.3.1);
  configure-pages v6.0.0, upload-pages-artifact v5.0.0, deploy-pages v5.0.1
  by commit SHA.
- 2026-12-11: colours checked by hand against WCAG: all text ≥ 6.1:1
  (links 6.7:1, muted text 7.8:1).

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p mspice-cli --test site` | 9 passed |

## Test changes

None.

## Open problems

- C8 Lighthouse ≥ 90: not run (no download of Lighthouse allowed here).

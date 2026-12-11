# 073 - Product website with downloads on GitHub Pages - Eval

## Setup

Local: `python -m http.server -d site 8000`. Link checker: `lychee site/` (or same tool pinned in workflow).

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | open http://localhost:8000/ and the 5 pages | all load, navigation works |
| C2 | R2 | positive | `releases.json` with test entry | Download page shows version, size, SHA-256, link |
| C3 | R2 | negative | remove eda entry | eda row shows `not released yet`, no `<a>` to a missing asset |
| C4 | R3 | positive | workflow file review: trigger | only `push` to `main` and `workflow_dispatch`; actions pinned by SHA |
| C5 | R3 | negative | add dead internal link in temp copy, run link check | check fails |
| C6 | R4 | positive | `file site/img/social-*.png` | four files, 1280 × 640 |
| C7 | R6 | positive | Licence page | four licences named with links |
| C8 | R7 | positive | Lighthouse (Chrome) on Home and Download | accessibility ≥ 90 |
| C9 | R7 | negative | JavaScript off | all content and download links still visible |
| C10 | R1 | negative | open `/nope.html` | 404 page with link to Home |
| C11 | R4 | negative | temp image 1280 × 641, size check | check fails |
| C12 | R5 | positive | images of 059 and studio#013 present | shown on Home and Features |
| C13 | R5 | negative | image file missing | placeholder with alt text, no broken image icon |
| C14 | R6 | negative | licence link to missing file in temp copy, link check | check fails |

## Required tests

- `all` (Rust tests unaffected), link check.

## Done when

- All checks pass. Henry switches Pages on after first merge to `main`.

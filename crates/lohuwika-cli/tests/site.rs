// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! LoHuWiKa#073: the website in `site/` (plain HTML and CSS, deployed by
//! `.github/workflows/pages.yml`). Checks links, images, navigation, the download table
//! from `site/releases.json`, the social images and the workflow.
//!
//! The download table in `site/download.html` (between `<!-- releases:start -->` and
//! `<!-- releases:end -->`) is generated from `site/releases.json`. After a change of
//! `releases.json`: `LOHUWIKA_SITE_WRITE=1 cargo test -p lohuwika-cli --test site` writes
//! it, then commit both files (docs/RELEASING.md).

mod support;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde_json::Value;
use support::ROOT;

const PAGES: [&str; 5] = [
    "index.html",
    "features.html",
    "download.html",
    "docs.html",
    "licence.html",
];
const REPOS: [&str; 4] = [
    "lohuwika",
    "lohuwika-studio",
    "lohuwika-emu",
    "lohuwika-eda",
];
const START: &str = "<!-- releases:start -->\n";
const END: &str = "<!-- releases:end -->";
/// Links into this repository: checked against the files here.
const OWN_REPO: &str = "https://github.com/H-Held/lohuwika/blob/main/";
/// Path of the site on GitHub Pages; the 404 page links from there (`<base>`).
const BASE: &str = "/LoHuWiKa/";

fn site_dir() -> std::path::PathBuf {
    Path::new(ROOT).join("site")
}

/// Text files of the site by path relative to `site/`, e.g. `img/x.svg`.
fn site_files() -> BTreeMap<String, Vec<u8>> {
    fn walk(dir: &Path, prefix: &str, out: &mut BTreeMap<String, Vec<u8>>) {
        for e in fs::read_dir(dir).expect("site dir") {
            let e = e.expect("entry");
            let name = format!("{prefix}{}", e.file_name().to_string_lossy());
            if e.path().is_dir() {
                walk(&e.path(), &format!("{name}/"), out);
            } else {
                out.insert(name, fs::read(e.path()).expect("read"));
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(&site_dir(), "", &mut out);
    out
}

fn text(files: &BTreeMap<String, Vec<u8>>, name: &str) -> String {
    String::from_utf8(files[name].clone()).expect("UTF-8")
}

/// Values of attribute `attr` (`href`, `src`) in `html`.
fn attrs(html: &str, attr: &str) -> Vec<String> {
    let needle = format!(" {attr}=\"");
    html.split(&needle)
        .skip(1)
        .filter_map(|p| p.find('"').map(|e| p[..e].to_owned()))
        .collect()
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn size_text(bytes: u64) -> String {
    #[allow(clippy::cast_precision_loss)]
    let b = bytes as f64;
    if b >= 1024.0 * 1024.0 {
        format!("{:.1} MiB", b / 1024.0 / 1024.0)
    } else {
        format!("{:.0} KiB", (b / 1024.0).ceil())
    }
}

/// HTML of the download table from `releases.json`; error on an invalid entry.
fn render_releases(json: &str) -> Result<String, String> {
    let v: Value = serde_json::from_str(json).map_err(|e| format!("releases.json: {e}"))?;
    let parts = v["parts"].as_array().ok_or("releases.json: no parts")?;
    let mut out = String::new();
    let mut seen = Vec::new();
    for p in parts {
        let repo = p["repo"].as_str().ok_or("part without repo")?;
        let name = p["name"].as_str().ok_or("part without name")?;
        if !REPOS.contains(&repo) {
            return Err(format!("unknown repo '{repo}'"));
        }
        seen.push(repo);
        out.push_str(&format!("      <h2>{}</h2>\n", escape(name)));
        let r = &p["release"];
        if r.is_null() {
            out.push_str("      <p class=\"status\">not released yet</p>\n");
            continue;
        }
        let version = r["version"].as_str().ok_or("release without version")?;
        let tag = r["tag"].as_str().ok_or("release without tag")?;
        let assets = r["assets"].as_array().ok_or("release without assets")?;
        if assets.is_empty() {
            return Err(format!("{repo} {version}: no assets"));
        }
        out.push_str(&format!(
            "      <p>Version {v} (<a href=\"https://github.com/H-Held/{repo}/releases/tag/{t}\">release notes</a>)</p>\n",
            v = escape(version),
            t = escape(tag)
        ));
        out.push_str("      <table>\n        <thead>\n          <tr><th scope=\"col\">File</th><th scope=\"col\">Size</th><th scope=\"col\">SHA-256</th></tr>\n        </thead>\n        <tbody>\n");
        for a in assets {
            let file = a["file"].as_str().ok_or("asset without file")?;
            let size = a["size"]
                .as_u64()
                .filter(|s| *s > 0)
                .ok_or("asset without size")?;
            let sha = a["sha256"].as_str().ok_or("asset without sha256")?;
            if sha.len() != 64 || !sha.bytes().all(|c| c.is_ascii_hexdigit()) {
                return Err(format!("{file}: sha256 is not 64 hex digits"));
            }
            out.push_str(&format!(
                "          <tr><td><a href=\"https://github.com/H-Held/{repo}/releases/download/{t}/{f}\">{f}</a></td><td>{s}</td><td><code>{h}</code></td></tr>\n",
                t = escape(tag),
                f = escape(file),
                s = size_text(size),
                h = sha.to_ascii_lowercase()
            ));
        }
        out.push_str("        </tbody>\n      </table>\n");
    }
    // A part missing from releases.json still gets its heading.
    for repo in REPOS.iter().filter(|r| !seen.contains(r)) {
        out.push_str(&format!(
            "      <h2>{repo}</h2>\n      <p class=\"status\">not released yet</p>\n"
        ));
    }
    Ok(out)
}

/// `download.html` with the table of `json` between the markers.
fn with_releases(page: &str, json: &str) -> Result<String, String> {
    let i = page.find(START).ok_or("no releases:start marker")? + START.len();
    let j = page.find(END).ok_or("no releases:end marker")?;
    Ok(format!(
        "{}{}{}",
        &page[..i],
        render_releases(json)?,
        &page[j..]
    ))
}

#[test]
fn download_page_matches_releases_json() {
    let dir = site_dir();
    let page = fs::read_to_string(dir.join("download.html")).expect("download.html");
    let json = fs::read_to_string(dir.join("releases.json")).expect("releases.json");
    let want = with_releases(&page, &json).expect("render");
    if std::env::var_os("LOHUWIKA_SITE_WRITE").is_some() {
        fs::write(dir.join("download.html"), &want).expect("write");
        return;
    }
    assert!(
        page == want,
        "site/download.html is not generated from site/releases.json; run LOHUWIKA_SITE_WRITE=1 cargo test -p lohuwika-cli --test site"
    );
}

const TEST_RELEASE: &str = r#"{ "parts": [
  { "repo": "lohuwika", "name": "LoHuWiKa simulator", "release": { "version": "0.1.0", "tag": "v0.1.0",
    "assets": [ { "file": "lohuwika-0.1.0-x86_64-unknown-linux-gnu.tar.gz", "size": 4718592,
      "sha256": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789ABCDEF" } ] } },
  { "repo": "lohuwika-studio", "name": "LoHuWiKa Studio", "release": null },
  { "repo": "lohuwika-emu", "name": "lohuwika-emu", "release": null }
] }"#;

#[test]
fn c2_c3_release_rows_and_missing_parts() {
    let html = render_releases(TEST_RELEASE).expect("render");
    // C2: version, size, SHA-256, link to the asset.
    assert!(html.contains("<p>Version 0.1.0 (<a href=\"https://github.com/H-Held/lohuwika/releases/tag/v0.1.0\">release notes</a>)</p>"), "{html}");
    assert!(html.contains("<a href=\"https://github.com/H-Held/lohuwika/releases/download/v0.1.0/lohuwika-0.1.0-x86_64-unknown-linux-gnu.tar.gz\">lohuwika-0.1.0-x86_64-unknown-linux-gnu.tar.gz</a>"), "{html}");
    assert!(html.contains("<td>4.5 MiB</td>"), "{html}");
    assert!(html
        .contains("<code>0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef</code>"));
    // C3: eda missing, studio and emu without release: "not released yet", no link.
    assert_eq!(html.matches("not released yet").count(), 3, "{html}");
    let eda = &html[html.find("<h2>lohuwika-eda</h2>").expect("eda heading")..];
    assert!(!eda.contains("<a "), "{eda}");
    assert_eq!(html.matches("<a href").count(), 2);
}

#[test]
fn invalid_release_entries_are_errors() {
    let bad_sha = TEST_RELEASE.replace("ABCDEF\"", "ABCDEG\"");
    assert_eq!(
        render_releases(&bad_sha),
        Err("lohuwika-0.1.0-x86_64-unknown-linux-gnu.tar.gz: sha256 is not 64 hex digits".into())
    );
    let no_size = TEST_RELEASE.replace("4718592", "0");
    assert_eq!(render_releases(&no_size), Err("asset without size".into()));
    let other = TEST_RELEASE.replace("\"lohuwika-emu\", \"name\"", "\"other\", \"name\"");
    assert_eq!(render_releases(&other), Err("unknown repo 'other'".into()));
    assert_eq!(size_text(1000), "1 KiB");
}

/// Problems of the site: dead internal links, images without file or alt text, pages
/// without the full navigation, scripts.
fn check_site(files: &BTreeMap<String, Vec<u8>>, repo_has: &dyn Fn(&str) -> bool) -> Vec<String> {
    let mut problems = Vec::new();
    for (name, bytes) in files {
        if !name.ends_with(".html") {
            continue;
        }
        let html = String::from_utf8_lossy(bytes);
        let dir = name.rfind('/').map_or("", |i| &name[..=i]);
        let resolve = |target: &str| -> String {
            match target.strip_prefix(BASE) {
                Some(rest) => rest.to_owned(),
                None if name == "404.html" && !target.starts_with('#') => target.to_owned(),
                None => format!("{dir}{target}"),
            }
        };
        let mut links = attrs(&html, "href");
        links.extend(attrs(&html, "src"));
        for l in &links {
            if let Some(anchor) = l.strip_prefix('#') {
                let id = format!("id=\"{anchor}\"");
                if !html.contains(&id) {
                    problems.push(format!("{name}: no anchor {l}"));
                }
            } else if let Some(path) = l.strip_prefix(OWN_REPO) {
                if !repo_has(path.split('#').next().unwrap_or("")) {
                    problems.push(format!("{name}: dead link {l}"));
                }
            } else if l.starts_with("https://") {
                // Other sites: not checked offline.
            } else if l.starts_with("http://") {
                problems.push(format!("{name}: insecure link {l}"));
            } else {
                let mut target = resolve(l.split('#').next().unwrap_or(""));
                if target.is_empty() || target.ends_with('/') {
                    target.push_str("index.html");
                }
                if !files.contains_key(&target) {
                    problems.push(format!("{name}: dead link {l}"));
                }
            }
        }
        for img in html.split("<img").skip(1) {
            let tag = &img[..img.find('>').unwrap_or(img.len())];
            if !tag.contains(" alt=\"") || tag.contains(" alt=\"\"") {
                problems.push(format!("{name}: image without alt text"));
            }
        }
        for p in PAGES {
            if !links.iter().any(|l| l == p || *l == format!("{BASE}{p}")) {
                problems.push(format!("{name}: no link to {p}"));
            }
        }
        if html.contains("<script") {
            problems.push(format!("{name}: uses JavaScript"));
        }
        if !html.contains("<html lang=\"en\">") || !html.contains("<title>") {
            problems.push(format!("{name}: no lang or title"));
        }
    }
    problems
}

fn repo_has(path: &str) -> bool {
    !path.is_empty() && Path::new(ROOT).join(path).exists()
}

#[test]
fn c1_site_links_images_and_navigation() {
    let files = site_files();
    for p in PAGES.iter().chain(&["404.html"]) {
        assert!(files.contains_key(*p), "{p} missing");
    }
    assert_eq!(check_site(&files, &repo_has), Vec::<String>::new());
}

#[test]
fn c5_c13_c14_dead_links_and_missing_images_fail() {
    let files = site_files();
    let change = |page: &str, from: &str, to: &str| {
        let mut f = files.clone();
        let t = text(&f, page);
        assert!(t.contains(from), "{from}");
        f.insert(page.to_owned(), t.replacen(from, to, 1).into_bytes());
        check_site(&f, &repo_has)
    };
    // C5: dead internal link.
    assert_eq!(
        change("docs.html", "href=\"index.html\"", "href=\"nope.html\""),
        ["docs.html: dead link nope.html"]
    );
    // C13: missing image file.
    assert_eq!(
        change("index.html", "img/example-rc-lowpass.svg", "img/gone.svg"),
        ["index.html: dead link img/gone.svg"]
    );
    // C14: licence link to a missing file.
    assert_eq!(
        change(
            "licence.html",
            "lohuwika/blob/main/library/LICENSE",
            "lohuwika/blob/main/library/LICENCE"
        ),
        ["licence.html: dead link https://github.com/H-Held/lohuwika/blob/main/library/LICENCE"]
    );
    // Other problems are found too.
    assert_eq!(
        change("features.html", "<img src", "<script></script><img src"),
        ["features.html: uses JavaScript"]
    );
    assert_eq!(
        change(
            "download.html",
            "href=\"licence.html\"",
            "href=\"#licence\""
        ),
        ["download.html: no anchor #licence"]
    );
    assert_eq!(
        change(
            "download.html",
            "<li><a href=\"docs.html\">Docs</a></li>",
            ""
        ),
        ["download.html: no link to docs.html"]
    );
}

#[test]
fn c10_not_found_page_links_home() {
    let files = site_files();
    let nf = text(&files, "404.html");
    assert!(nf.contains("<base href=\"/LoHuWiKa/\">"));
    assert!(nf.contains("<a href=\"index.html\">Go to the home page</a>"));
}

#[test]
fn c7_licence_page_names_all_licences() {
    let files = site_files();
    let l = text(&files, "licence.html");
    assert!(l.contains("free to use, not for resale"));
    // TC-095-2: exact Commons Clause sentence, eda row and scope of "not for
    // resale" (Henry 2026-12-11, review of 073).
    let flat = l.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(flat.contains(
        "The Commons Clause forbids selling LoHuWiKa and LoHuWiKa Studio, or a product or \
         service, for a fee or other consideration (including hosting, consulting or \
         support), whose value derives entirely or substantially from them."
    ));
    assert!(flat.contains("<td>lohuwika-eda</td><td>GPL-3.0-or-later</td>"));
    for (name, page) in files.iter().filter(|(n, _)| n.ends_with(".html")) {
        let page = String::from_utf8_lossy(page);
        assert!(!page.contains("LoHuWiKa is free to use"), "{name}");
    }
    for (name, link) in [
        (
            "Apache-2.0 with Commons Clause",
            "H-Held/lohuwika/blob/main/LICENSE",
        ),
        ("CC BY 4.0", "H-Held/lohuwika/blob/main/library/LICENSE"),
        ("GPL-2.0-or-later", "H-Held/lohuwika-emu/blob/dev/LICENSE"),
        (
            "GPL-3.0",
            "H-Held/lohuwika-eda/blob/mspice-eda/10.0-dev/LICENSE",
        ),
    ] {
        assert!(l.contains(name), "{name}");
        assert!(
            l.contains(&format!("href=\"https://github.com/{link}\"")),
            "{link}"
        );
    }
}

/// Width and height of a PNG from its IHDR chunk.
fn png_size(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 24 || &bytes[..8] != b"\x89PNG\r\n\x1a\n" || &bytes[12..16] != b"IHDR" {
        return None;
    }
    let w = u32::from_be_bytes(bytes[16..20].try_into().ok()?);
    let h = u32::from_be_bytes(bytes[20..24].try_into().ok()?);
    Some((w, h))
}

#[test]
fn c6_c11_social_images_are_1280_by_640() {
    let files = site_files();
    for repo in REPOS {
        let png = &files[&format!("img/social-{repo}.png")];
        assert_eq!(png_size(png), Some((1280, 640)), "{repo}");
    }
    // C11: 1280 x 641 fails.
    let mut wrong = files["img/social-lohuwika.png"].clone();
    wrong[20..24].copy_from_slice(&641_u32.to_be_bytes());
    assert_eq!(png_size(&wrong), Some((1280, 641)));
    assert!(png_size(b"not a png at all, really not").is_none());
}

#[test]
fn c4_pages_workflow_only_on_main_and_pinned() {
    let wf =
        fs::read_to_string(Path::new(ROOT).join(".github/workflows/pages.yml")).expect("pages.yml");
    let on = &wf[wf.find("\non:\n").expect("on:")..wf.find("\npermissions:").expect("permissions")];
    assert_eq!(
        on.trim(),
        "on:\n  push:\n    branches: [main]\n  workflow_dispatch:"
    );
    let uses: Vec<&str> = wf
        .lines()
        .filter_map(|l| {
            l.trim()
                .strip_prefix("- uses: ")
                .or(l.trim().strip_prefix("uses: "))
        })
        .collect();
    assert!(uses.len() >= 4, "{uses:?}");
    for u in uses {
        let sha = u
            .split('@')
            .nth(1)
            .unwrap_or("")
            .split(' ')
            .next()
            .unwrap_or("");
        assert!(
            sha.len() == 40 && sha.bytes().all(|c| c.is_ascii_hexdigit()),
            "not pinned by commit: {u}"
        );
    }
    assert!(wf.contains("actions/deploy-pages@"));
    assert!(wf.contains("path: site"));
}

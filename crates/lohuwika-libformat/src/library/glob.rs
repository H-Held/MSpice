// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Glob patterns of the `parts` and `exclude` keys (SPEC section 2): `*` and
//! `?` match within one path segment, `**` matches any number of segments.

use std::path::Path;

/// True if the pattern contains a wildcard.
pub fn has_wildcards(pattern: &str) -> bool {
    pattern.contains(['*', '?'])
}

/// Wildcard match of one segment with backtracking for `*`.
fn match_segment(p: &[u8], s: &[u8]) -> bool {
    let (mut pi, mut si) = (0usize, 0usize);
    let mut star: Option<usize> = None;
    let mut mark = 0usize;
    while si < s.len() {
        if pi < p.len() && (p[pi] == b'?' || p[pi] == s[si]) {
            pi += 1;
            si += 1;
        } else if pi < p.len() && p[pi] == b'*' {
            star = Some(pi);
            pi += 1;
            mark = si;
        } else if let Some(st) = star {
            pi = st + 1;
            mark += 1;
            si = mark;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == b'*' {
        pi += 1;
    }
    pi == p.len()
}

fn match_path(ps: &[&str], i: usize, ss: &[&str], j: usize) -> bool {
    if i == ps.len() {
        return j == ss.len();
    }
    if ps[i] == "**" {
        return (j..=ss.len()).any(|k| match_path(ps, i + 1, ss, k));
    }
    if j == ss.len() {
        return false;
    }
    match_segment(ps[i].as_bytes(), ss[j].as_bytes()) && match_path(ps, i + 1, ss, j + 1)
}

/// Collects the relative paths (forward slashes) of all regular files below
/// `base`, without following directory links.
fn collect(base: &Path, rel: &str, out: &mut Vec<String>) {
    let dir = if rel.is_empty() {
        base.to_path_buf()
    } else {
        base.join(rel)
    };
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let child = if rel.is_empty() {
            name
        } else {
            format!("{rel}/{name}")
        };
        let is_dir = entry.file_type().is_ok_and(|t| t.is_dir());
        if is_dir {
            collect(base, &child, out);
        } else if entry.path().is_file() {
            out.push(child);
        }
    }
}

/// Expands a glob pattern relative to `dir`. Returns relative paths with `/`,
/// sorted.
pub fn glob_files(dir: &str, pattern: &str) -> Vec<String> {
    let mut all = Vec::new();
    collect(
        Path::new(if dir.is_empty() { "." } else { dir }),
        "",
        &mut all,
    );
    let ps: Vec<&str> = pattern.split('/').collect();
    let mut out: Vec<String> = all
        .into_iter()
        .filter(|rel| {
            let ss: Vec<&str> = rel.split('/').collect();
            match_path(&ps, 0, &ss, 0)
        })
        .collect();
    out.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wildcard_matching() {
        assert!(match_segment(b"*.toml", b"a.toml"));
        assert!(!match_segment(b"*.toml", b"a.csv"));
        assert!(match_segment(b"a?c", b"abc"));
        assert!(match_path(&["**", "*.toml"], 0, &["x", "y", "z.toml"], 0));
        assert!(match_path(&["extra", "*.toml"], 0, &["extra", "a.toml"], 0));
        assert!(!match_path(
            &["extra", "*.toml"],
            0,
            &["extra", "sub", "a.toml"],
            0
        ));
    }
}

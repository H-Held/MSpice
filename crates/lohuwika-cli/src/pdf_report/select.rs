// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Check selection of the PDF report (LoHuWiKa#096 R2): names or glob patterns (`*`, `?`).

use super::sources::Check;
use super::Failure;

/// Whether `name` matches `pattern`: `*` any text (also empty), `?` one character, all other
/// characters literally.
pub(crate) fn glob(pattern: &str, name: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let n: Vec<char> = name.chars().collect();
    // Greedy match with backtracking to the last `*`.
    let (mut i, mut j) = (0, 0);
    let mut star: Option<(usize, usize)> = None;
    while j < n.len() {
        if i < p.len() && (p[i] == '?' || p[i] == n[j]) {
            i += 1;
            j += 1;
        } else if i < p.len() && p[i] == '*' {
            star = Some((i, j));
            i += 1;
        } else if let Some((si, sj)) = star {
            i = si + 1;
            j = sj + 1;
            star = Some((si, sj + 1));
        } else {
            return false;
        }
    }
    p[i..].iter().all(|c| *c == '*')
}

fn has_wildcard(p: &str) -> bool {
    p.contains(['*', '?'])
}

/// Chosen checks (indices in report order) and the notices for checks that an include names
/// and an exclude removes. `include` `None`: all checks.
///
/// # Errors
/// E1300 for an include pattern that matches no check; E1306 when nothing is left (also
/// for an empty `include`).
pub(crate) fn select(
    checks: &[Check],
    include: Option<&[String]>,
    exclude: &[String],
) -> Result<(Vec<usize>, Vec<String>), Failure> {
    if let Some(inc) = include {
        for p in inc {
            if !checks.iter().any(|c| glob(p, &c.name)) {
                return Err(Failure::code(
                    "E1300",
                    format!("report check pattern '{p}' matches no check"),
                ));
            }
        }
    }
    let mut chosen = Vec::new();
    let mut notices = Vec::new();
    for (k, c) in checks.iter().enumerate() {
        let included = include.map_or(true, |inc| inc.iter().any(|p| glob(p, &c.name)));
        if !included {
            continue;
        }
        if exclude.iter().any(|p| glob(p, &c.name)) {
            let named =
                include.is_some_and(|inc| inc.iter().any(|p| !has_wildcard(p) && *p == c.name));
            if named {
                notices.push(format!("notice: check '{}' excluded", c.name));
            }
            continue;
        }
        chosen.push(k);
    }
    if chosen.is_empty() {
        // `[report] checks = []` selects nothing; nothing was excluded (LoHuWiKa#130).
        let why = if include.is_some_and(<[String]>::is_empty) {
            "empty check list"
        } else {
            "all excluded"
        };
        return Err(Failure::code(
            "E1306",
            format!("report selects no check ({why})"),
        ));
    }
    Ok((chosen, notices))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glob_patterns() {
        assert!(glob("vout_*", "vout_pp"));
        assert!(glob(
            "layout.kelvin.*",
            "layout.kelvin.kelvin_asymmetric.R5"
        ));
        assert!(glob("v?", "va"));
        assert!(glob("*", ""));
        assert!(glob("a*b*c", "aXbYbc"));
        assert!(!glob("vout_*", "vin"));
        assert!(!glob("v?", "v"));
        assert!(!glob("layout.kelvin.*", "layout.kelvin"));
        assert!(!glob("abc", "abcd"));
    }
}

// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Redaction of secrets and home paths before anything reaches a trace file (R3).

use serde_json::{Map, Value};

/// Replacement text for a secret.
pub const REDACTED: &str = "<redacted>";

/// Key names whose values are always secret (compared in lower case).
const SECRET_KEYS: [&str; 8] = [
    "token",
    "password",
    "secret",
    "key",
    "authorization",
    "apikey",
    "passwd",
    "credentials",
];

/// Key suffixes after `_` or `-` that mark a secret, e.g. `api_key`, `client-secret`.
const SECRET_SUFFIXES: [&str; 4] = ["token", "password", "secret", "key"];

/// Prefixes of strings that are credentials themselves (HTTP auth schemes, common token forms).
const SECRET_PREFIXES: [&str; 8] = [
    "bearer ",
    "basic ",
    "ghp_",
    "gho_",
    "ghs_",
    "ghu_",
    "github_pat_",
    "sk-",
];

/// Whether a value under `key` must be redacted.
pub fn is_secret_key(key: &str) -> bool {
    let k = key.to_ascii_lowercase();
    if SECRET_KEYS.contains(&k.as_str()) {
        return true;
    }
    SECRET_SUFFIXES.iter().any(|s| {
        k.len() > s.len() + 1
            && k.ends_with(s)
            && matches!(k.as_bytes()[k.len() - s.len() - 1], b'_' | b'-')
    })
}

/// Whether a string value is a credential (see [`SECRET_PREFIXES`]).
fn is_secret_text(text: &str) -> bool {
    let t = text.trim_start();
    let lower: String = t.chars().take(12).collect::<String>().to_ascii_lowercase();
    SECRET_PREFIXES.iter().any(|p| lower.starts_with(p)) || lower.starts_with("authorization")
}

/// Redacts secrets and shortens home paths to `~/...`.
#[derive(Clone, Debug, Default)]
pub struct Redactor {
    /// Home directory without trailing separator; `None`: no path shortening.
    home: Option<String>,
}

impl Redactor {
    /// Redactor for this home directory. An empty or root home shortens nothing.
    pub fn new(home: Option<&str>) -> Self {
        let home = home
            .map(|h| h.trim_end_matches(['/', '\\']).to_owned())
            .filter(|h| !h.is_empty());
        Self { home }
    }

    /// Redacted copy of a JSON value.
    pub fn value(&self, v: &Value) -> Value {
        match v {
            Value::String(s) => Value::String(self.text(s)),
            Value::Array(items) => Value::Array(items.iter().map(|i| self.value(i)).collect()),
            Value::Object(map) => {
                let mut out = Map::new();
                for (k, item) in map {
                    let item = if is_secret_key(k) {
                        Value::String(REDACTED.to_owned())
                    } else {
                        self.value(item)
                    };
                    out.insert(k.clone(), item);
                }
                Value::Object(out)
            }
            other => other.clone(),
        }
    }

    /// Redacted copy of a text: credentials become [`REDACTED`], home paths `~/...`.
    pub fn text(&self, text: &str) -> String {
        if is_secret_text(text) {
            return REDACTED.to_owned();
        }
        match &self.home {
            Some(home) => shorten_home(text, home),
            None => text.to_owned(),
        }
    }
}

/// Replace every `home` followed by a separator or the end of a path with `~`, separator `/`.
fn shorten_home(text: &str, home: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(pos) = rest.find(home) {
        let after = &rest[pos + home.len()..];
        out.push_str(&rest[..pos]);
        match after.chars().next() {
            Some('/' | '\\') => {
                out.push_str("~/");
                rest = &after[1..];
            }
            None | Some('\'' | '"' | ' ' | ':' | ';' | ',' | ')' | ']') => {
                out.push('~');
                rest = after;
            }
            Some(_) => {
                // Only a prefix of a longer name, e.g. `/home/al` in `/home/alice`.
                out.push_str(home);
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn secret_keys_and_values_are_redacted() {
        let r = Redactor::new(None);
        let v = r.value(&json!({
            "token": "abc123", "Password": "p", "api_key": "k", "client-secret": "s",
            "headers": {"Authorization": "x"}, "auth": "Bearer abc", "gh": "ghp_123",
            "list": [{"key": 1}],
        }));
        assert_eq!(
            v,
            json!({
                "token": REDACTED, "Password": REDACTED, "api_key": REDACTED,
                "client-secret": REDACTED, "headers": {"Authorization": REDACTED},
                "auth": REDACTED, "gh": REDACTED, "list": [{"key": REDACTED}],
            })
        );
    }

    #[test]
    fn ordinary_keys_and_values_stay() {
        let r = Redactor::new(None);
        let v = json!({"keyboard": "k", "monkey": 3, "tokens_est": 4, "path": "a/b", "n": null});
        assert_eq!(r.value(&v), v);
        assert!(!is_secret_key("_key"));
    }

    #[test]
    fn home_paths_become_tilde() {
        let r = Redactor::new(Some("/home/al/"));
        assert_eq!(r.text("/home/al/x"), "~/x");
        assert_eq!(
            r.text("cannot read '/home/al/a.cir'"),
            "cannot read '~/a.cir'"
        );
        assert_eq!(r.text("/home/al"), "~");
        let w = Redactor::new(Some("C:\\Users\\al"));
        assert_eq!(w.text("C:\\Users\\al\\p\\b.kicad_pcb"), "~/p\\b.kicad_pcb");
    }

    #[test]
    fn longer_names_and_other_paths_stay() {
        let r = Redactor::new(Some("/home/al"));
        assert_eq!(r.text("/home/alice/x"), "/home/alice/x");
        assert_eq!(r.text("/tmp/home/al2"), "/tmp/home/al2");
        assert_eq!(Redactor::new(Some("/")).text("/x"), "/x");
    }
}

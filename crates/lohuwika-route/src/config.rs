// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! `[route]` section of `lohuwika-layout.toml` (R3):
//!
//! ```toml
//! [route.layers]
//! "In1.Cu" = "blocked"   # plane layer: no tracks, vias pass, plane zones are via targets
//! "In2.Cu" = "route"
//! ```
//!
//! Layers not listed are routed. Other sections belong to the layout tools and are skipped.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use lohuwika_libformat::toml::{self, Data};

use crate::RouteError;

/// Default file name, next to the board (shared with `lohuwika layout`).
pub const DEFAULT_NAME: &str = "lohuwika-layout.toml";
/// Name of the config file before the rename; used when `lohuwika-layout.toml` is missing.
pub const OLD_DEFAULT_NAME: &str = "mspice-layout.toml"; // alter-name-fallback

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Config {
    pub path: PathBuf,
    /// Layer name to `true` = route, `false` = blocked.
    pub layers: BTreeMap<String, bool>,
}

impl Config {
    pub fn blocked(&self) -> Vec<String> {
        self.layers
            .iter()
            .filter(|(_, r)| !**r)
            .map(|(n, _)| n.clone())
            .collect()
    }
}

fn invalid(path: &Path, line: usize, why: &str) -> RouteError {
    RouteError::input(
        "E1367",
        format!("invalid config {}:{line}: {why}", path.display()),
    )
}

/// Load the config: `explicit`, else `lohuwika-layout.toml` next to the board if it exists.
pub fn load(explicit: Option<&Path>, board: &Path) -> Result<Config, RouteError> {
    let path = match explicit {
        Some(p) => p.to_owned(),
        None => {
            let mut p = board.with_file_name(DEFAULT_NAME);
            if !p.is_file() {
                p = board.with_file_name(OLD_DEFAULT_NAME);
            }
            if !p.is_file() {
                return Ok(Config::default());
            }
            p
        }
    };
    let bytes = std::fs::read(&path).map_err(|e| {
        RouteError::input(
            "E1367",
            format!("cannot read config '{}': {e}", path.display()),
        )
    })?;
    let doc = toml::parse_bytes(&bytes).map_err(|e| invalid(&path, e.pos.line, &e.message))?;
    let mut cfg = Config {
        path: path.clone(),
        layers: BTreeMap::new(),
    };
    let Some(route) = doc.entry("route") else {
        return Ok(cfg);
    };
    let Data::Table(t) = &route.value.data else {
        return Err(invalid(
            &path,
            route.key_span.start.line,
            "[route] must be a table",
        ));
    };
    for e in &t.entries {
        let line = e.key_span.start.line;
        if e.key != "layers" {
            return Err(invalid(
                &path,
                line,
                &format!("unknown key 'route.{}'", e.key),
            ));
        }
        let Data::Table(ls) = &e.value.data else {
            return Err(invalid(&path, line, "[route.layers] must be a table"));
        };
        for l in &ls.entries {
            let line = l.key_span.start.line;
            let mode = match l.value.as_str() {
                Some("route") => true,
                Some("blocked") => false,
                _ => {
                    return Err(invalid(
                        &path,
                        line,
                        &format!("layer '{}' must be \"route\" or \"blocked\"", l.key),
                    ))
                }
            };
            cfg.layers.insert(l.key.clone(), mode);
        }
    }
    Ok(cfg)
}

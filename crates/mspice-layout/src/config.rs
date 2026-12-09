// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors
//! Config file `mspice-layout.toml` (R3) and name addressing (R4).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use mspice_libformat::toml::{self, Data, Node, Table};

use crate::board::Board;
use crate::{sha256, LayoutError};

/// Default file name, looked up next to the board.
pub const DEFAULT_NAME: &str = "mspice-layout.toml";
/// Default of `compare.same_percent`.
pub const SAME_PERCENT: f64 = 1.0;

/// A named entry of a tool section: the board items it covers.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub tool: String,
    pub name: String,
    pub nets: Vec<String>,
    pub pads: Vec<String>,
    pub refs: Vec<String>,
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub name: String,
    pub members: Vec<String>,
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub path: PathBuf,
    pub sha256: String,
    pub same_percent: f64,
    pub entries: Vec<Entry>,
    pub groups: Vec<Group>,
}

/// Tools with a config section and the keys of their entries.
const TOOL_SECTIONS: [&str; 1] = ["info"];
const ENTRY_KEYS: [&str; 4] = ["name", "nets", "pads", "refs"];

impl Config {
    /// Empty config (no file).
    pub fn none() -> Self {
        Config {
            path: PathBuf::new(),
            sha256: String::new(),
            same_percent: SAME_PERCENT,
            entries: Vec::new(),
            groups: Vec::new(),
        }
    }

    /// Entries of `tool`, limited to the members of `group` if given (E0703 for an unknown
    /// group).
    pub fn entries_for(&self, tool: &str, group: Option<&str>) -> Result<Vec<&Entry>, LayoutError> {
        let members: Option<&Group> = match group {
            Some(g) => Some(
                self.groups
                    .iter()
                    .find(|x| x.name == g)
                    .ok_or_else(|| LayoutError::input("E0703", format!("unknown group '{g}'")))?,
            ),
            None => None,
        };
        Ok(self
            .entries
            .iter()
            .filter(|e| e.tool == tool)
            .filter(|e| match members {
                Some(g) => g.members.contains(&e.name),
                None => true,
            })
            .collect())
    }

    /// Check every name against the board (R4, E0703).
    pub fn check_names(&self, board: &Board) -> Result<(), LayoutError> {
        let nets = board.nets();
        for e in &self.entries {
            for n in &e.nets {
                if !nets.contains(n.as_str()) {
                    return Err(unknown("net", n));
                }
            }
            for p in &e.pads {
                if board.pad(p).is_none() {
                    return Err(unknown("pad", p));
                }
            }
            for r in &e.refs {
                if board.footprint(r).is_none() {
                    return Err(unknown("ref", r));
                }
            }
        }
        let names: BTreeSet<&str> = self.entries.iter().map(|e| e.name.as_str()).collect();
        for g in &self.groups {
            for m in &g.members {
                if !names.contains(m.as_str()) {
                    return Err(unknown("entry", m));
                }
            }
        }
        Ok(())
    }
}

fn unknown(kind: &str, name: &str) -> LayoutError {
    LayoutError::input("E0703", format!("unknown {kind} '{name}'"))
}

/// Load `explicit`, or `mspice-layout.toml` next to the board if it exists, or no config.
pub fn load(explicit: Option<&Path>, board: &Path) -> Result<Config, LayoutError> {
    let path = match explicit {
        Some(p) => p.to_owned(),
        None => {
            let p = board.with_file_name(DEFAULT_NAME);
            if !p.is_file() {
                return Ok(Config::none());
            }
            p
        }
    };
    let bytes = std::fs::read(&path).map_err(|e| {
        LayoutError::input(
            "E0705",
            format!("cannot read config '{}': {e}", path.display()),
        )
    })?;
    let text = String::from_utf8_lossy(&bytes);
    let doc = toml::parse(&text).map_err(|e| invalid(&path, e.pos.line, &e.message))?;
    let mut cfg = Config::none();
    cfg.path = path.clone();
    cfg.sha256 = sha256::hex(&bytes);
    for top in &doc.entries {
        match top.key.as_str() {
            "compare" => {
                let t = table(&path, &top.value, "compare")?;
                for e in &t.entries {
                    if e.key != "same_percent" {
                        return Err(unknown_key(&path, &e.key, e.key_span.start.line));
                    }
                    cfg.same_percent = e
                        .value
                        .as_f64()
                        .filter(|v| v.is_finite() && *v >= 0.0)
                        .ok_or_else(|| {
                            invalid(
                                &path,
                                e.key_span.start.line,
                                "same_percent must be a number >= 0",
                            )
                        })?;
                }
            }
            "group" => {
                for g in tables(&path, &top.value, "group")? {
                    for e in &g.entries {
                        if e.key != "name" && e.key != "members" {
                            return Err(unknown_key(&path, &e.key, e.key_span.start.line));
                        }
                    }
                    let line = g.span.start.line;
                    cfg.groups.push(Group {
                        name: req_str(&path, g, "name", line)?,
                        members: str_list(&path, g, "members")?,
                        line,
                    });
                }
            }
            tool if TOOL_SECTIONS.contains(&tool) => {
                let t = table(&path, &top.value, tool)?;
                for e in &t.entries {
                    if e.key != "entry" {
                        return Err(unknown_key(&path, &e.key, e.key_span.start.line));
                    }
                    for en in tables(&path, &e.value, "entry")? {
                        for k in &en.entries {
                            if !ENTRY_KEYS.contains(&k.key.as_str()) {
                                return Err(unknown_key(&path, &k.key, k.key_span.start.line));
                            }
                        }
                        let line = en.span.start.line;
                        cfg.entries.push(Entry {
                            tool: tool.to_owned(),
                            name: req_str(&path, en, "name", line)?,
                            nets: str_list(&path, en, "nets")?,
                            pads: str_list(&path, en, "pads")?,
                            refs: str_list(&path, en, "refs")?,
                            line,
                        });
                    }
                }
            }
            other => return Err(unknown_key(&path, other, top.key_span.start.line)),
        }
    }
    let mut seen = BTreeSet::new();
    for (name, line) in cfg
        .entries
        .iter()
        .map(|e| (&e.name, e.line))
        .chain(cfg.groups.iter().map(|g| (&g.name, g.line)))
    {
        if !seen.insert(name.clone()) {
            return Err(invalid(&path, line, &format!("name '{name}' used twice")));
        }
    }
    Ok(cfg)
}

fn unknown_key(path: &Path, key: &str, line: usize) -> LayoutError {
    LayoutError::input(
        "E0702",
        format!("unknown key '{key}' in {}:{line}", path.display()),
    )
}

fn invalid(path: &Path, line: usize, what: &str) -> LayoutError {
    LayoutError::input(
        "E0705",
        format!("invalid config {}:{line}: {what}", path.display()),
    )
}

fn table<'a>(path: &Path, n: &'a Node, key: &str) -> Result<&'a Table, LayoutError> {
    n.as_table()
        .ok_or_else(|| invalid(path, n.span.start.line, &format!("'{key}' must be a table")))
}

fn tables<'a>(path: &Path, n: &'a Node, key: &str) -> Result<Vec<&'a Table>, LayoutError> {
    let err = || {
        invalid(
            path,
            n.span.start.line,
            &format!("'{key}' must be an array of tables ([[{key}]])"),
        )
    };
    let items = n.as_array().ok_or_else(err)?;
    items.iter().map(|i| i.as_table().ok_or_else(err)).collect()
}

fn req_str(path: &Path, t: &Table, key: &str, line: usize) -> Result<String, LayoutError> {
    match t.get(key) {
        Some(n) => n
            .as_str()
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| {
                invalid(
                    path,
                    n.span.start.line,
                    &format!("'{key}' must be a non-empty string"),
                )
            }),
        None => Err(invalid(path, line, &format!("'{key}' missing"))),
    }
}

fn str_list(path: &Path, t: &Table, key: &str) -> Result<Vec<String>, LayoutError> {
    let Some(n) = t.get(key) else {
        return Ok(Vec::new());
    };
    let err = || {
        invalid(
            path,
            n.span.start.line,
            &format!("'{key}' must be an array of strings"),
        )
    };
    match &n.data {
        Data::Array(items) => items
            .iter()
            .map(|i| i.as_str().map(str::to_owned).ok_or_else(err))
            .collect(),
        _ => Err(err()),
    }
}

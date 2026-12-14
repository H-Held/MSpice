// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Checking context for one file: reports diagnostics with locations and
//! provides the typed table checks (unknown keys, missing keys, value types,
//! choices) used by every part of the validator.

use crate::diag::{Diagnostics, Loc};
use crate::toml::{Node, Pos, Table};
use crate::util::{join_quoted, suggest, suggestion_hint};

/// Expected type of a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VT {
    String,
    Int,
    /// Integer or float.
    Number,
    Bool,
    Table,
    Array,
    ArrayOfTables,
    ArrayOfStrings,
    /// Number or string (quantity or expression).
    Value,
    Any,
}

/// Allowed key of a table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeySpec {
    pub name: &'static str,
    pub vt: VT,
    pub required: bool,
}

/// An optional key.
pub const fn opt(name: &'static str, vt: VT) -> KeySpec {
    KeySpec {
        name,
        vt,
        required: false,
    }
}

/// A required key.
pub const fn req(name: &'static str, vt: VT) -> KeySpec {
    KeySpec {
        name,
        vt,
        required: true,
    }
}

/// A key that exists elsewhere in the format but is not allowed here.
#[derive(Debug, Clone)]
pub struct Misplaced {
    pub key: &'static str,
    pub hint: String,
}

impl Misplaced {
    /// Creates a misplaced-key entry.
    pub fn new(key: &'static str, hint: impl Into<String>) -> Self {
        Misplaced {
            key,
            hint: hint.into(),
        }
    }
}

/// Human name of an expected type.
pub fn vt_name(vt: VT) -> &'static str {
    match vt {
        VT::String => "a string",
        VT::Int => "an integer",
        VT::Number => "a number",
        VT::Bool => "a boolean (true or false)",
        VT::Table => "a table",
        VT::Array => "an array",
        VT::ArrayOfTables => "an array of tables ([[...]])",
        VT::ArrayOfStrings => "an array of strings",
        VT::Value => "a number or a string (quantity like \"4.7 kOhm\" or expression \"{...}\")",
        VT::Any => "a value",
    }
}

/// True if the node has the expected type.
pub fn matches(n: &Node, vt: VT) -> bool {
    match vt {
        VT::String => n.is_string(),
        VT::Int => n.is_integer(),
        VT::Number => n.is_number(),
        VT::Bool => n.is_bool(),
        VT::Table => n.is_table(),
        VT::Array => n.is_array(),
        VT::ArrayOfTables => n.as_array().is_some_and(|a| a.iter().all(Node::is_table)),
        VT::ArrayOfStrings => n.as_array().is_some_and(|a| a.iter().all(Node::is_string)),
        VT::Value => n.is_number() || n.is_string(),
        VT::Any => true,
    }
}

/// File-level context: the diagnostics and the display name of the file.
pub struct Ctx<'a> {
    pub diags: &'a mut Diagnostics,
    pub file: String,
}

impl<'a> Ctx<'a> {
    /// Creates a context for one file.
    pub fn new(diags: &'a mut Diagnostics, file: impl Into<String>) -> Self {
        Ctx {
            diags,
            file: file.into(),
        }
    }

    /// Location of a position in this file.
    pub fn at_pos(&self, p: Pos) -> Loc {
        Loc::new(self.file.clone(), p.line, p.col)
    }

    /// Location of the start of a node.
    pub fn at(&self, n: &Node) -> Loc {
        self.at_pos(n.span.start)
    }

    /// Location of the start of a table.
    pub fn at_table(&self, t: &Table) -> Loc {
        self.at_pos(t.span.start)
    }

    /// Location of a key; the table if the key does not exist.
    pub fn key_at(&self, t: &Table, key: &str) -> Loc {
        match t.entry(key) {
            Some(e) => self.at_pos(e.key_span.start),
            None => self.at_table(t),
        }
    }

    /// Caret length of a value: the quoted length for strings, the width of
    /// the source text for other values on one line.
    pub fn value_len(&self, n: &Node) -> usize {
        if let Some(s) = n.as_str() {
            return s.len() + 2;
        }
        let (s, e) = (n.span.start, n.span.end);
        if s.line == e.line && e.col > s.col {
            return e.col - s.col;
        }
        1
    }

    /// Reports a diagnostic.
    pub fn report(
        &mut self,
        code: &str,
        loc: Loc,
        msg: impl Into<String>,
        hint: impl Into<String>,
        len: usize,
    ) {
        self.diags.report(code, loc, msg, hint, len);
    }

    /// Reports a diagnostic with a caret of one character and no hint.
    pub fn report1(
        &mut self,
        code: &str,
        loc: Loc,
        msg: impl Into<String>,
        hint: impl Into<String>,
    ) {
        self.diags.report(code, loc, msg, hint, 1);
    }

    /// Checks the keys of a table: unknown keys (E0004), missing required
    /// keys (E0005) and wrong types (E0006). Returns false if anything was
    /// reported.
    pub fn keys(
        &mut self,
        t: &Table,
        where_: &str,
        spec: &[KeySpec],
        misplaced: &[Misplaced],
    ) -> bool {
        let mut ok = true;
        let mut suggested: Vec<&str> = Vec::new();
        let names: Vec<&str> = spec.iter().map(|s| s.name).collect();
        for e in &t.entries {
            let key = e.key.as_str();
            let v = &e.value;
            let Some(s) = spec.iter().find(|s| s.name == key) else {
                ok = false;
                if let Some(m) = misplaced.iter().find(|m| m.key == key) {
                    let loc = self.at_pos(e.key_span.start);
                    self.report(
                        "E0004",
                        loc,
                        format!("key `{key}` is not allowed in {where_}"),
                        m.hint.clone(),
                        key.len(),
                    );
                } else {
                    let sug = suggest(key, &names);
                    if !sug.is_empty() && !t.contains(&sug) {
                        if let Some(name) = names.iter().find(|n| **n == sug) {
                            suggested.push(*name);
                        }
                    }
                    let loc = self.at_pos(e.key_span.start);
                    let hint = suggestion_hint(key, &names, "keys", 12);
                    self.report(
                        "E0004",
                        loc,
                        format!("unknown key `{key}` in {where_}"),
                        hint,
                        key.len(),
                    );
                }
                continue;
            };
            if !matches(v, s.vt) {
                ok = false;
                let hint = if s.vt == VT::ArrayOfTables && v.is_table() {
                    format!("write `[[{key}]]` for each entry instead of a single table")
                } else if s.vt == VT::Value && v.is_bool() {
                    "booleans are not values; write a number such as 1 or a quantity such as \"1 V\"".to_string()
                } else if s.vt == VT::String && v.is_number() {
                    "put the value in quotes".to_string()
                } else {
                    String::new()
                };
                let msg = format!(
                    "`{key}` in {where_} must be {}, found {}",
                    vt_name(s.vt),
                    v.type_name()
                );
                let len = self.value_len(v);
                let loc = self.at(v);
                self.report("E0006", loc, msg, hint, len);
            }
        }
        for s in spec {
            if s.required && !t.contains(s.name) && !suggested.contains(&s.name) {
                ok = false;
                let loc = self.at_table(t);
                self.report(
                    "E0005",
                    loc,
                    format!("missing required key `{}` in {where_}", s.name),
                    format!("add `{} = ...` ({})", s.name, vt_name(s.vt)),
                    1,
                );
            }
        }
        ok
    }

    /// The string value of a key, if present and a string.
    pub fn str(&self, t: &Table, key: &str) -> Option<String> {
        t.get(key).and_then(Node::as_str).map(str::to_string)
    }

    /// The boolean value of a key, if present and a boolean.
    pub fn boolean(&self, t: &Table, key: &str) -> Option<bool> {
        t.get(key).and_then(Node::as_bool)
    }

    /// The string elements of an array key (other elements are skipped).
    pub fn strings(&self, t: &Table, key: &str) -> Vec<String> {
        t.get(key)
            .and_then(Node::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Node::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Reads a string that must be one of `choices`; reports E0007.
    /// Returns `None` if absent, not a string, or invalid.
    pub fn choice(
        &mut self,
        t: &Table,
        key: &str,
        choices: &[&str],
        where_: &str,
    ) -> Option<String> {
        let n = t.get(key)?;
        let v = n.as_str()?;
        if choices.contains(&v) {
            return Some(v.to_string());
        }
        let sug = suggest(v, choices);
        let hint = if sug.is_empty() {
            format!("allowed values: {}", join_quoted(choices, 0))
        } else {
            format!("did you mean `{sug}`?")
        };
        let msg = format!(
            "`{key}` in {where_} must be one of {}, found `{v}`",
            join_quoted(choices, 0)
        );
        let len = self.value_len(n);
        let loc = self.at(n);
        self.report("E0007", loc, msg, hint, len);
        None
    }
}

// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors
//! TOML documents as an owned tree with source positions.
//!
//! The text is parsed with `toml_edit`; the tree is copied into this module's
//! types so that the checks work on one simple model. Positions are 1-based
//! lines and 1-based columns counted in characters, as the reference tool
//! reports them. A table's position is the position of its header (`[` or
//! `[[`), an inline table's position is its `{`.

use std::ops::Range;

use toml_edit::{ImDocument, Item, Value};

/// 1-based line and column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Pos {
    pub line: usize,
    pub col: usize,
}

/// Start and end (exclusive) of a construct.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: Pos,
    pub end: Pos,
}

/// Kind of a date or time value (only needed for messages).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateKind {
    Date,
    Time,
    DateTime,
}

/// The payload of a node.
#[derive(Debug, Clone, PartialEq)]
pub enum Data {
    Str(String),
    Int(i64),
    Float(f64),
    Bool(bool),
    Date(DateKind),
    Array(Vec<Node>),
    Table(Table),
}

/// A value with its position.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub span: Span,
    pub data: Data,
}

/// A table: its header position and its entries in document order.
#[derive(Debug, Clone, PartialEq)]
pub struct Table {
    pub span: Span,
    pub entries: Vec<Entry>,
}

/// One `key = value` pair.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub key: String,
    pub key_span: Span,
    pub value: Node,
}

/// A syntax error with the position where it was found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub message: String,
    pub pos: Pos,
}

impl Node {
    /// The string value, if this is a string.
    pub fn as_str(&self) -> Option<&str> {
        match &self.data {
            Data::Str(s) => Some(s),
            _ => None,
        }
    }

    /// The table, if this is a table.
    pub fn as_table(&self) -> Option<&Table> {
        match &self.data {
            Data::Table(t) => Some(t),
            _ => None,
        }
    }

    /// The elements, if this is an array (including arrays of tables).
    pub fn as_array(&self) -> Option<&[Node]> {
        match &self.data {
            Data::Array(a) => Some(a),
            _ => None,
        }
    }

    /// The boolean value, if this is a boolean.
    pub fn as_bool(&self) -> Option<bool> {
        match self.data {
            Data::Bool(b) => Some(b),
            _ => None,
        }
    }

    /// The integer value, if this is an integer.
    pub fn as_i64(&self) -> Option<i64> {
        match self.data {
            Data::Int(i) => Some(i),
            _ => None,
        }
    }

    /// The number as a float (integers and floats), like `value<double>()`.
    pub fn as_f64(&self) -> Option<f64> {
        match self.data {
            Data::Int(i) => Some(i as f64),
            Data::Float(f) => Some(f),
            _ => None,
        }
    }

    /// True for strings.
    pub fn is_string(&self) -> bool {
        matches!(self.data, Data::Str(_))
    }

    /// True for integers.
    pub fn is_integer(&self) -> bool {
        matches!(self.data, Data::Int(_))
    }

    /// True for floats.
    pub fn is_float(&self) -> bool {
        matches!(self.data, Data::Float(_))
    }

    /// True for integers and floats.
    pub fn is_number(&self) -> bool {
        self.is_integer() || self.is_float()
    }

    /// True for booleans.
    pub fn is_bool(&self) -> bool {
        matches!(self.data, Data::Bool(_))
    }

    /// True for tables.
    pub fn is_table(&self) -> bool {
        matches!(self.data, Data::Table(_))
    }

    /// True for arrays.
    pub fn is_array(&self) -> bool {
        matches!(self.data, Data::Array(_))
    }

    /// Name of the type in messages ("a string", "an integer", ...).
    pub fn type_name(&self) -> &'static str {
        match self.data {
            Data::Str(_) => "a string",
            Data::Int(_) => "an integer",
            Data::Float(_) => "a float",
            Data::Bool(_) => "a boolean",
            Data::Table(_) => "a table",
            Data::Array(_) => "an array",
            Data::Date(DateKind::Date) => "a date",
            Data::Date(DateKind::Time) => "a time",
            Data::Date(DateKind::DateTime) => "a date-time",
        }
    }
}

impl Table {
    /// The node of a key.
    pub fn get(&self, key: &str) -> Option<&Node> {
        self.entries.iter().find(|e| e.key == key).map(|e| &e.value)
    }

    /// The entry of a key.
    pub fn entry(&self, key: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.key == key)
    }

    /// True if the key exists.
    pub fn contains(&self, key: &str) -> bool {
        self.entries.iter().any(|e| e.key == key)
    }
}

/// Maps byte offsets to line and column.
struct LineIndex<'a> {
    text: &'a str,
    starts: Vec<usize>,
}

impl<'a> LineIndex<'a> {
    fn new(text: &'a str) -> Self {
        let mut starts = vec![0usize];
        for (i, b) in text.bytes().enumerate() {
            if b == b'\n' {
                starts.push(i + 1);
            }
        }
        LineIndex { text, starts }
    }

    fn pos(&self, offset: usize) -> Pos {
        let offset = offset.min(self.text.len());
        let idx = match self.starts.binary_search(&offset) {
            Ok(i) => i,
            Err(i) => i.saturating_sub(1),
        };
        let line_start = self.starts[idx];
        let col = self
            .text
            .get(line_start..offset)
            .map_or(0, |s| s.chars().count())
            + 1;
        Pos { line: idx + 1, col }
    }

    fn span(&self, range: Option<Range<usize>>) -> Span {
        match range {
            Some(r) => Span {
                start: self.pos(r.start),
                end: self.pos(r.end),
            },
            None => {
                let p = Pos { line: 1, col: 1 };
                Span { start: p, end: p }
            }
        }
    }

    fn table(&self, t: &toml_edit::Table) -> Table {
        let entries = t
            .iter()
            .filter_map(|(key, item)| {
                let value = self.item(item)?;
                Some(Entry {
                    key: key.to_string(),
                    key_span: self.span(t.key(key).and_then(|k| k.span())),
                    value,
                })
            })
            .collect();
        Table {
            span: self.span(t.span()),
            entries,
        }
    }

    fn inline_table(&self, t: &toml_edit::InlineTable) -> Table {
        let entries = t
            .iter()
            .map(|(key, value)| Entry {
                key: key.to_string(),
                key_span: self.span(t.key(key).and_then(|k| k.span())),
                value: self.value(value),
            })
            .collect();
        Table {
            span: self.span(t.span()),
            entries,
        }
    }

    fn item(&self, item: &Item) -> Option<Node> {
        match item {
            Item::None => None,
            Item::Value(v) => Some(self.value(v)),
            Item::Table(t) => Some(Node {
                span: self.span(t.span()),
                data: Data::Table(self.table(t)),
            }),
            Item::ArrayOfTables(a) => {
                let elems: Vec<Node> = a
                    .iter()
                    .map(|t| Node {
                        span: self.span(t.span()),
                        data: Data::Table(self.table(t)),
                    })
                    .collect();
                Some(Node {
                    span: self.span(a.span()),
                    data: Data::Array(elems),
                })
            }
        }
    }

    fn value(&self, v: &Value) -> Node {
        let span = self.span(v.span());
        let data = match v {
            Value::String(f) => Data::Str(f.value().clone()),
            Value::Integer(f) => Data::Int(*f.value()),
            Value::Float(f) => Data::Float(*f.value()),
            Value::Boolean(f) => Data::Bool(*f.value()),
            Value::Datetime(f) => {
                let d = f.value();
                Data::Date(match (d.date.is_some(), d.time.is_some()) {
                    (true, false) => DateKind::Date,
                    (false, true) => DateKind::Time,
                    _ => DateKind::DateTime,
                })
            }
            Value::Array(a) => Data::Array(a.iter().map(|e| self.value(e)).collect()),
            Value::InlineTable(t) => Data::Table(self.inline_table(t)),
        };
        Node { span, data }
    }
}

/// Parses a TOML document into an owned tree.
pub fn parse(text: &str) -> Result<Table, ParseError> {
    let index = LineIndex::new(text);
    match ImDocument::parse(text) {
        Ok(doc) => {
            let mut root = index.table(doc.as_table());
            // The document itself starts at the top of the file.
            root.span.start = Pos { line: 1, col: 1 };
            Ok(root)
        }
        Err(e) => {
            let offset = e.span().map_or(0, |r| r.start);
            let message = syntax_message(e.message(), text, offset);
            Err(ParseError {
                message,
                pos: index.pos(offset),
            })
        }
    }
}

/// The reference tool reports syntax errors with the wording of toml++.
/// The common cases are reproduced; other errors keep the wording of
/// `toml_edit`.
fn syntax_message(message: &str, text: &str, offset: usize) -> String {
    let at_control = text
        .get(offset..)
        .and_then(|s| s.chars().next())
        .is_some_and(|c| (c as u32) < 0x20 && c != '\t' || c as u32 == 0x7f);
    if message == "invalid basic string" && at_control {
        return "TOML syntax error: Error while parsing string: unescaped control characters other than TAB \
                (U+0009) are explicitly prohibited"
            .to_string();
    }
    format!("TOML syntax error: {}", message.replace('\n', "; "))
}

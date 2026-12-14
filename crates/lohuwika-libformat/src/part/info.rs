// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Data collected from one part file, used by the cross-file checks and by
//! the merge command.

use std::collections::BTreeMap;

use crate::diag::Loc;

/// A name with its location, used for references in other files.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NamedLoc {
    pub name: String,
    pub loc: Loc,
    pub len: usize,
}

/// A declared parameter of a part.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParamInfo {
    pub name: String,
    pub ty: String,
    pub unit: String,
    pub adjustable: bool,
    pub choices: Vec<String>,
}

/// A use of another part inside a model (`[[model.elements]]` with `part`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PartRef {
    /// Element name, for messages.
    pub element: String,
    /// Referenced part id.
    pub target: String,
    /// Location of the `part` value.
    pub loc: Loc,
    pub len: usize,
    /// Instance parameter names.
    pub params: Vec<NamedLoc>,
    /// Instance feature names.
    pub features: Vec<NamedLoc>,
    pub nodes_is_table: bool,
    /// Number of nodes in array form.
    pub node_count: usize,
    /// Pin names in table form.
    pub node_pins: Vec<NamedLoc>,
    pub nodes_loc: Loc,
}

/// Everything the cross-file checks need to know about a part file.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PartInfo {
    /// TOML parsed and `[part].id` read.
    pub loaded: bool,
    /// File system path.
    pub path: String,
    /// Path used in diagnostics.
    pub display: String,
    /// Library name ("" for loose files).
    pub library: String,
    pub id: String,
    pub version: String,
    pub id_loc: Loc,
    pub id_len: usize,
    pub pins: Vec<String>,
    pub params: BTreeMap<String, ParamInfo>,
    pub features: Vec<String>,
    pub refs: Vec<PartRef>,
    /// Data files relative to the part file directory.
    pub data_files: Vec<String>,
    /// File text with normalised line endings.
    pub content: String,
}

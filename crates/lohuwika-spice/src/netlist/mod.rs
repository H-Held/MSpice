// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! SPICE netlist reading and flattening with ngspice names (see the module documentation
//! of each file for the rules).
//!
//! Flow: [`read_spice_file`] / [`read_spice_text`] -> [`Deck`] -> [`flatten`] ->
//! [`FlatNetlist`].

mod definitions;
mod flatten;
mod model;
mod read;

pub use definitions::{collect_definitions, Definitions, ModelDef, Scope, SubcktDef};
pub use flatten::{flatten, flatten_with_parts, load_spice_file};
pub use model::{
    CardParam, Deck, Directive, FlatElement, FlatModel, FlatNetlist, FlattenOptions, PartCard,
    ReadOptions, ReportItem, ReportKind,
};
pub use read::{read_spice_file, read_spice_text, take_file_read_time};

pub use crate::lexer::{split_assignments, tokenize_line, Line, SourceLoc};

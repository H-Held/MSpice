// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Checks for one part file (SPEC sections 4-15) and for sets of parts
//! (cross-file references, duplicate ids). The order of the checks follows
//! SPEC.md.

mod behavior;
mod bench;
mod checker;
mod curves;
mod features;
mod info;
mod model;
mod params;
mod partset;
mod pins;
mod resolve;
mod spec;
mod state;

pub use checker::check_part_file;
pub use info::{NamedLoc, ParamInfo, PartInfo, PartRef};
pub use partset::check_part_set;

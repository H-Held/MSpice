// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors
//! mspice-spice: SPICE netlist lexer, reader, flattener and expressions (port of the C++
//! `io` layer, see docs/RUST_MIGRATION.md).
//!
//! Expressions: [`expr`] parses, resolves, folds and compiles B-source expressions to a
//! flat [`expr::Tape`] that [`expr::evaluate`] runs on `f64`, the extended-precision
//! [`mspice_core::ext::DoubleDouble`] (reference values) or `Dual<N>` (exact gradients).

pub mod expr;

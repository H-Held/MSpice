// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Port of `core/version.hpp` (C++ namespace `lohuwika::core`).

/// Version string of the engine.
///
/// ```
/// assert_eq!(lohuwika_core::version::version(), "0.1.0-dev");
/// ```
#[must_use]
pub fn version() -> &'static str {
    "0.1.0-dev"
}

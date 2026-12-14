// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Errors of a co-simulation run: codes E1020 to E1029 (`docs/api/cosim.md`).

/// Error of a co-simulation run, shown as `error <code>: <text>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CosimError {
    pub code: &'static str,
    pub text: String,
}

impl CosimError {
    #[must_use]
    pub fn new(code: &'static str, text: impl Into<String>) -> Self {
        Self {
            code,
            text: text.into(),
        }
    }

    /// The run stopped after it started: the samples up to `t_acc` are valid and are
    /// written with the line `# stopped at <t> s`.
    #[must_use]
    pub fn keeps_samples(&self) -> bool {
        matches!(self.code, "E1022" | "E1023" | "E1028" | "E1013")
    }
}

impl std::fmt::Display for CosimError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "error {}: {}", self.code, self.text)
    }
}

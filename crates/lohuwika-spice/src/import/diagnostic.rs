// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Diagnostics of the importer and the error type that carries them.

use std::fmt;

use crate::netlist::SourceLoc;

/// One problem found in a netlist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    /// File of the offending line, empty when not tied to a line.
    pub file: String,
    /// 1-based line, 0 when unknown.
    pub line: usize,
    /// One-line message, e.g. `r1: invalid number '1x'`.
    pub message: String,
}

impl Diagnostic {
    /// Diagnostic for the line at `loc`.
    pub fn new(loc: &SourceLoc, message: impl Into<String>) -> Self {
        Self {
            file: loc.file.clone(),
            line: loc.line,
            message: message.into(),
        }
    }

    /// `file:line: error: message`, or `error: message` without a location. A message that
    /// starts with an error code (`E1000: ...`, LoHuWiKa#054) gives `error E1000: ...`.
    ///
    /// ```
    /// use lohuwika_spice::import::Diagnostic;
    /// let d = Diagnostic { file: "a.cir".into(), line: 3, message: "bad".into() };
    /// assert_eq!(d.format(), "a.cir:3: error: bad");
    /// let d = Diagnostic { file: "a.cir".into(), line: 3, message: "E1002: .meas m: bad".into() };
    /// assert_eq!(d.format(), "a.cir:3: error E1002: .meas m: bad");
    /// ```
    #[must_use]
    pub fn format(&self) -> String {
        self.format_with("error")
    }

    /// Like [`format`](Self::format) with another severity word (e.g. `warning`).
    #[must_use]
    pub fn format_with(&self, severity: &str) -> String {
        let mut s = String::new();
        if !self.file.is_empty() {
            s.push_str(&self.file);
            if self.line > 0 {
                s.push_str(&format!(":{}", self.line));
            }
            s.push_str(": ");
        }
        s.push_str(severity);
        let m = self.message.as_bytes();
        let coded =
            m.len() > 6 && m[0] == b'E' && m[1..5].iter().all(u8::is_ascii_digit) && m[5] == b':';
        s.push_str(if coded { " " } else { ": " });
        s.push_str(&self.message);
        s
    }
}

/// Netlist that cannot be simulated; holds one diagnostic per problem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportError {
    diagnostics: Vec<Diagnostic>,
}

impl ImportError {
    /// Error from the diagnostics, in netlist order.
    #[must_use]
    pub fn new(diagnostics: Vec<Diagnostic>) -> Self {
        Self { diagnostics }
    }

    /// All problems in netlist order.
    #[must_use]
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }
}

impl fmt::Display for ImportError {
    /// The formatted diagnostics, one per line (the C++ `what()` text).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let lines: Vec<String> = self.diagnostics.iter().map(Diagnostic::format).collect();
        f.write_str(&lines.join("\n"))
    }
}

impl std::error::Error for ImportError {}

/// Result of the importer.
pub(crate) type Result<T> = std::result::Result<T, ImportError>;

/// Error for one location.
pub(crate) fn fail<T>(loc: &SourceLoc, message: impl Into<String>) -> Result<T> {
    Err(ImportError::new(vec![Diagnostic::new(loc, message)]))
}

// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Error type of the simulation core.

use std::fmt;

/// Errors of the simulation core.
///
/// The C++ engine throws `std::invalid_argument` for invalid parameters and
/// `std::runtime_error` for singular matrices and failed Newton iterations; the two variants
/// keep that distinction. The messages are the C++ messages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// A parameter, element or argument is invalid (C++ `std::invalid_argument`).
    InvalidArgument(String),
    /// The solver failed: singular matrix or no convergence (C++ `std::runtime_error`).
    Solver(String),
}

impl Error {
    /// Human readable message without the variant name.
    #[must_use]
    pub fn message(&self) -> &str {
        match self {
            Error::InvalidArgument(m) | Error::Solver(m) => m,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.message())
    }
}

impl std::error::Error for Error {}

/// Result alias of the simulation core.
pub type Result<T> = std::result::Result<T, Error>;

/// Shorthand for returning [`Error::InvalidArgument`].
pub(crate) fn invalid<T>(message: impl Into<String>) -> Result<T> {
    Err(Error::InvalidArgument(message.into()))
}

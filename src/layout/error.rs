// SPDX-License-Identifier: GPL-3.0-or-later

//! Layout validation and codec errors.

use std::fmt;

/// Error produced by layout validation or serialization.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LayoutError {
    /// Bounds or structural invariant failed.
    Invalid(String),
    /// Serialized layout exceeded the byte bound.
    TooLarge,
    /// Serialized layout could not be parsed.
    Malformed(String),
}

impl fmt::Display for LayoutError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(message) => write!(formatter, "invalid layout: {message}"),
            Self::TooLarge => formatter.write_str("layout exceeds size limit"),
            Self::Malformed(message) => write!(formatter, "malformed layout: {message}"),
        }
    }
}

impl std::error::Error for LayoutError {}

impl LayoutError {
    pub(crate) fn invalid(message: impl Into<String>) -> Self {
        Self::Invalid(message.into())
    }

    pub(crate) fn malformed(message: impl Into<String>) -> Self {
        Self::Malformed(message.into())
    }
}

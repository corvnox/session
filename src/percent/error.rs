// SPDX-License-Identifier: GPL-3.0-or-later

//! Percent-decoding errors.

use std::fmt;

/// Error returned when decoding an untrusted percent-encoded token.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecodeError {
    /// Input exceeded the caller's byte bound.
    TooLarge,
    /// A `%` was not followed by two hexadecimal digits.
    InvalidEscape,
    /// Decoded bytes were not valid UTF-8.
    InvalidUtf8,
}

impl fmt::Display for DecodeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge => formatter.write_str("encoded token exceeds limit"),
            Self::InvalidEscape => formatter.write_str("invalid percent escape"),
            Self::InvalidUtf8 => formatter.write_str("decoded token is not UTF-8"),
        }
    }
}

impl std::error::Error for DecodeError {}

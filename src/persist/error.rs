// SPDX-License-Identifier: GPL-3.0-or-later

//! Persistence and state-path errors.

use std::fmt;
use std::io;

/// Error produced by state path resolution, file I/O or codec parsing.
#[derive(Debug)]
pub enum PersistError {
    /// Underlying filesystem failure.
    Io(io::Error),
    /// State file or buffer exceeded the documented bound.
    TooLarge {
        /// Maximum accepted bytes.
        limit: usize,
    },
    /// State file content was malformed or inconsistent.
    Corrupt(String),
    /// No usable XDG or home state directory was available.
    NoStateDir,
}

impl fmt::Display for PersistError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "state I/O error: {error}"),
            Self::TooLarge { limit } => write!(formatter, "state exceeds {limit} bytes"),
            Self::Corrupt(message) => write!(formatter, "corrupt state: {message}"),
            Self::NoStateDir => formatter.write_str("no state directory available"),
        }
    }
}

impl std::error::Error for PersistError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for PersistError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later

//! Shell integration and asset installation errors.

use std::fmt;
use std::io;

/// Error returned by OSC helpers, SSH bootstrap and asset installers.
#[derive(Debug)]
pub enum ShellError {
    /// Underlying filesystem failure.
    Io(io::Error),
    /// Invalid OSC progress state or percentage.
    InvalidProgress,
    /// Invalid OSC 133 exit status.
    InvalidStatus,
    /// Invalid SSH host or terminfo name.
    InvalidHost,
    /// Destination path is unsafe or unusable.
    InvalidDestination,
    /// External installer command failed.
    Install(String),
}

impl fmt::Display for ShellError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "shell asset I/O error: {error}"),
            Self::InvalidProgress => {
                formatter.write_str("progress state must be 0..=3 and 0..=100")
            }
            Self::InvalidStatus => formatter.write_str("exit status must be 0..=255"),
            Self::InvalidHost => formatter.write_str("invalid host or term name"),
            Self::InvalidDestination => formatter.write_str("invalid install destination"),
            Self::Install(message) => write!(formatter, "install failed: {message}"),
        }
    }
}

impl std::error::Error for ShellError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for ShellError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

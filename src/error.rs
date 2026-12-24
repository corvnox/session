// SPDX-License-Identifier: GPL-3.0-or-later

//! Typed session errors bridging PTY and input failures.

use std::fmt;

use corvnox_input::InputError;
use corvnox_platform::PtyError;

/// Error returned by session operations.
#[derive(Debug)]
pub enum SessionError {
    /// PTY backend or handle failure.
    Pty(PtyError),
    /// Input encoding failure.
    Input(InputError),
    /// Pending PTY input reached its documented bound.
    InputBackpressure {
        /// Maximum queued bytes accepted.
        limit: usize,
    },
}

impl fmt::Display for SessionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Pty(error) => write!(formatter, "pty error: {error}"),
            Self::Input(error) => write!(formatter, "input error: {error}"),
            Self::InputBackpressure { limit } => {
                write!(formatter, "pending PTY input exceeds {limit} bytes")
            }
        }
    }
}

impl std::error::Error for SessionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Pty(error) => Some(error),
            Self::Input(error) => Some(error),
            Self::InputBackpressure { .. } => None,
        }
    }
}

impl From<PtyError> for SessionError {
    fn from(error: PtyError) -> Self {
        Self::Pty(error)
    }
}

impl From<InputError> for SessionError {
    fn from(error: InputError) -> Self {
        Self::Input(error)
    }
}

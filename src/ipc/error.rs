// SPDX-License-Identifier: GPL-3.0-or-later

//! IPC transport and protocol errors.

use std::fmt;
use std::io;

use super::error_code::ErrorCode;

/// Error returned by framing, auth, client and server IPC operations.
#[derive(Debug)]
pub enum IpcError {
    /// Socket or stream I/O failure.
    Io(io::Error),
    /// Read or write timed out.
    Timeout,
    /// Malformed frame, line or payload.
    Protocol(String),
    /// Frame or payload exceeded a byte bound.
    TooLarge {
        /// Maximum accepted bytes.
        limit: usize,
    },
    /// Peer rejected the request with a stable code.
    Denied {
        /// Error code returned by the peer.
        code: ErrorCode,
        /// Short human-readable message (never contains secrets).
        message: String,
    },
}

impl fmt::Display for IpcError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "ipc I/O error: {error}"),
            Self::Timeout => formatter.write_str("ipc operation timed out"),
            Self::Protocol(message) => write!(formatter, "ipc protocol error: {message}"),
            Self::TooLarge { limit } => write!(formatter, "ipc frame exceeds {limit} bytes"),
            Self::Denied { code, message } => write!(formatter, "ipc denied ({code}): {message}"),
        }
    }
}

impl std::error::Error for IpcError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for IpcError {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => Self::Timeout,
            _ => Self::Io(error),
        }
    }
}

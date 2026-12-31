// SPDX-License-Identifier: GPL-3.0-or-later

//! Daemon startup and protocol errors.

use std::fmt;

use corvnox_platform::PtyError;

use super::super::ipc::IpcError;
use super::super::layout::LayoutError;
use super::super::persist::PersistError;

/// Error produced by daemon setup, state operations or shutdown.
#[derive(Debug)]
pub enum DaemonError {
    /// Persistence failure.
    Persist(PersistError),
    /// IPC socket or protocol failure.
    Ipc(IpcError),
    /// PTY spawn or transport failure.
    Pty(PtyError),
    /// Layout mutation failure.
    Layout(LayoutError),
    /// Another daemon already owns the socket.
    AlreadyRunning,
    /// Thread join or background task failure.
    Background(String),
}

impl fmt::Display for DaemonError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Persist(error) => write!(formatter, "daemon persist error: {error}"),
            Self::Ipc(error) => write!(formatter, "daemon ipc error: {error}"),
            Self::Pty(error) => write!(formatter, "daemon pty error: {error}"),
            Self::Layout(error) => write!(formatter, "daemon layout error: {error}"),
            Self::AlreadyRunning => formatter.write_str("daemon already running"),
            Self::Background(message) => write!(formatter, "daemon background error: {message}"),
        }
    }
}

impl std::error::Error for DaemonError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Persist(error) => Some(error),
            Self::Ipc(error) => Some(error),
            Self::Pty(error) => Some(error),
            Self::Layout(error) => Some(error),
            Self::AlreadyRunning | Self::Background(_) => None,
        }
    }
}

impl From<PersistError> for DaemonError {
    fn from(error: PersistError) -> Self {
        Self::Persist(error)
    }
}

impl From<IpcError> for DaemonError {
    fn from(error: IpcError) -> Self {
        Self::Ipc(error)
    }
}

impl From<PtyError> for DaemonError {
    fn from(error: PtyError) -> Self {
        Self::Pty(error)
    }
}

impl From<LayoutError> for DaemonError {
    fn from(error: LayoutError) -> Self {
        Self::Layout(error)
    }
}

impl From<std::io::Error> for DaemonError {
    fn from(error: std::io::Error) -> Self {
        Self::Persist(PersistError::Io(error))
    }
}

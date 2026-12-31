// SPDX-License-Identifier: GPL-3.0-or-later

//! CLI error types.

use std::fmt;

use super::super::daemon::DaemonError;
use super::super::ipc::IpcError;
use super::super::persist::PersistError;
use super::super::shell::ShellError;

/// Error returned by argument parsing or command execution.
#[derive(Debug)]
pub enum CliError {
    /// Invalid command line usage.
    Usage(String),
    /// Daemon startup/shutdown failure.
    Daemon(DaemonError),
    /// IPC client failure.
    Ipc(IpcError),
    /// Persistence failure.
    Persist(PersistError),
    /// Shell/terminfo helper failure.
    Shell(ShellError),
    /// Output write failure.
    Io(std::io::Error),
}

impl fmt::Display for CliError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(message) => write!(formatter, "usage error: {message}"),
            Self::Daemon(error) => write!(formatter, "{error}"),
            Self::Ipc(error) => write!(formatter, "{error}"),
            Self::Persist(error) => write!(formatter, "{error}"),
            Self::Shell(error) => write!(formatter, "{error}"),
            Self::Io(error) => write!(formatter, "output error: {error}"),
        }
    }
}

impl std::error::Error for CliError {}

impl From<DaemonError> for CliError {
    fn from(error: DaemonError) -> Self {
        Self::Daemon(error)
    }
}

impl From<IpcError> for CliError {
    fn from(error: IpcError) -> Self {
        Self::Ipc(error)
    }
}

impl From<PersistError> for CliError {
    fn from(error: PersistError) -> Self {
        Self::Persist(error)
    }
}

impl From<ShellError> for CliError {
    fn from(error: ShellError) -> Self {
        Self::Shell(error)
    }
}

impl From<std::io::Error> for CliError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

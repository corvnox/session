// SPDX-License-Identifier: GPL-3.0-or-later

//! UI-agnostic session host for Corvnox Terminal.
//!
//! Provides direct one-pane PTY hosting plus Fase 2 session primitives:
//! layout model, bounded XDG persistence, local/SSH stdio transports,
//! versioned capability-checked IPC, a background daemon, shell integration
//! helpers and the `corvnox-session` CLI.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[cfg(unix)]
pub mod cli;
#[cfg(unix)]
pub mod daemon;
mod direct;
mod error;
mod host;
pub mod ipc;
pub mod layout;
mod pane;
pub mod percent;
pub mod persist;
pub mod shell;
pub mod transport;

pub use error::SessionError;
pub use host::SessionHost;
pub use pane::{MAX_PENDING_INPUT_BYTES, Pane, PumpReport};
pub use transport::{LocalPty, MemoryTransport, SshStdio, Transport, TransportKind};

pub use corvnox_kernel::TerminalColors;

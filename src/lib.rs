// SPDX-License-Identifier: GPL-3.0-or-later

//! UI-agnostic session host for Corvnox Terminal.
//!
//! This first slice provides a direct one-pane host: a real or replay PTY is
//! pumped through `corvnox-kernel`, while keys, mouse, focus, paste and IME
//! commits are encoded by `corvnox-input` and written back to the PTY.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod direct;
mod error;
mod host;
mod pane;

pub use error::SessionError;
pub use host::SessionHost;
pub use pane::{MAX_PENDING_INPUT_BYTES, Pane, PumpReport};

pub use corvnox_kernel::TerminalColors;

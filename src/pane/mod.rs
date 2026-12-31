// SPDX-License-Identifier: GPL-3.0-or-later

//! Single PTY-backed pane wiring kernel screen, input encoder and PTY handle.

mod accessors;
mod construct;
mod input;
mod modes;
mod state;

pub use state::{MAX_PENDING_INPUT_BYTES, Pane, PumpReport};

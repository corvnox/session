// SPDX-License-Identifier: GPL-3.0-or-later

//! In-memory fake transport for bounded transport and pane tests.

mod handle;
mod probe;
mod state;

pub use state::MemoryTransport;

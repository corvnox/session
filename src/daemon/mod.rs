// SPDX-License-Identifier: GPL-3.0-or-later

//! Background session daemon over a local Unix socket.

mod bounds;
mod connection;
mod context;
mod error;
mod output;
mod server;
mod state;
mod systemd;

pub use bounds::{DEFAULT_OUTPUT_LIMIT, DEFAULT_POLL_INTERVAL, MAX_CLIENTS, SYSTEMD_UNIT_TEMPLATE};
pub use error::DaemonError;
pub use output::OutputBuffer;
pub use server::{Daemon, DaemonConfig, DaemonHandle};
pub use systemd::{install_systemd_unit, systemd_unit_path};

// SPDX-License-Identifier: GPL-3.0-or-later

//! Command-line client for the session daemon and asset installers.

mod args;
mod commands;
mod error;
mod paths;
mod runner;

pub use args::{Cli, Command, USAGE, parse_args};
pub use error::CliError;
pub use runner::run;

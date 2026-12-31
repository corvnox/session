// SPDX-License-Identifier: GPL-3.0-or-later

//! CLI argument model and parsing.

mod attach;
mod command;
mod globals;
mod install;
mod new;
mod panes;
mod parse;

pub use command::{Cli, Command};
pub use parse::{USAGE, parse_args};

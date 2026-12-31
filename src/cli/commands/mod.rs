// SPDX-License-Identifier: GPL-3.0-or-later

//! CLI command implementations.

mod attach;
mod client;
mod daemon;
mod install;
mod panes;
mod version;

pub(crate) use client::{
    daemon_command, install_shell_command, install_terminfo_command, remote_command,
    version_command,
};

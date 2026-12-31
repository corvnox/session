// SPDX-License-Identifier: GPL-3.0-or-later

//! CLI runner dispatching local and remote commands.

use std::io::Write;

use super::args::Cli;
use super::args::{Command, USAGE};
use super::commands;
use super::error::CliError;

/// Runs a parsed CLI command writing output to `out`.
pub fn run(cli: Cli, out: &mut dyn Write) -> Result<(), CliError> {
    match &cli.command {
        Command::Help => {
            write!(out, "{USAGE}")?;
            Ok(())
        }
        Command::Version => commands::version_command(out),
        Command::InstallShell { dir } => commands::install_shell_command(dir.as_deref(), out),
        Command::InstallTerminfo { dir } => commands::install_terminfo_command(dir.as_deref(), out),
        Command::Daemon => commands::daemon_command(&cli),
        Command::List
        | Command::New { .. }
        | Command::Attach { .. }
        | Command::Send { .. }
        | Command::Resize { .. }
        | Command::Close { .. }
        | Command::Shutdown => commands::remote_command(&cli, out),
    }
}

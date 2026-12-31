// SPDX-License-Identifier: GPL-3.0-or-later

//! Top-level CLI command parsing.

use super::attach;
use super::command::{Cli, Command};
use super::globals::parse_globals;
use super::install;
use super::new;
use super::panes;
use crate::cli::error::CliError;

/// Usage text for `--help`.
pub const USAGE: &str = "\
Usage: corvnox-session [OPTIONS] <COMMAND>

Commands:
  daemon                          Run the session daemon
  list                            List panes
  new [--cols N] [--rows N] [--program PROG] [--arg ARG]...
  attach <pane> [--offset N] [--max N] [--follow]
  send <pane> <text...> [--raw]
  resize <pane> <cols> <rows>
  close <pane>
  shutdown                        Stop the daemon
  install-shell [dir]
  install-terminfo [dir]
  version | help

Options:
  --state-dir DIR   Override state directory
  --socket PATH     Override IPC socket path
  --token PATH      Override auth token file
";

/// Parses arguments (excluding argv[0]).
pub fn parse_args(args: Vec<String>) -> Result<Cli, CliError> {
    let options = parse_globals(args)?;
    let (state_dir, socket, token, rest) = (
        options.state_dir,
        options.socket,
        options.token,
        options.rest,
    );
    let Some((command, tail)) = rest.split_first() else {
        return Err(CliError::Usage("missing command".into()));
    };
    let command = match command.as_str() {
        "daemon" => panes::no_args(tail, Command::Daemon)?,
        "list" => panes::no_args(tail, Command::List)?,
        "shutdown" => panes::no_args(tail, Command::Shutdown)?,
        "new" => new::parse(tail)?,
        "attach" => attach::parse(tail)?,
        "send" => panes::parse_send(tail)?,
        "resize" => panes::parse_resize(tail)?,
        "close" => panes::parse_close(tail)?,
        "install-shell" => install::parse(tail, true)?,
        "install-terminfo" => install::parse(tail, false)?,
        "version" | "--version" | "-V" => panes::no_args(tail, Command::Version)?,
        "help" | "--help" | "-h" => panes::no_args(tail, Command::Help)?,
        other => return Err(CliError::Usage(format!("unknown command: {other}"))),
    };
    Ok(Cli {
        state_dir,
        socket,
        token,
        command,
    })
}

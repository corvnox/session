// SPDX-License-Identifier: GPL-3.0-or-later

//! CLI command dispatch helpers bridging local installers and IPC.

use std::io::Write;

use super::super::super::ipc::{Capability, ErrorCode, IpcClient, IpcError};
use super::super::args::{Cli, Command};
use super::super::error::CliError;
use super::super::paths::{TargetPaths, load_control_token, resolve};
use super::{attach, daemon, install, panes, version};

pub(crate) fn install_shell_command(
    dir: Option<&std::path::Path>,
    out: &mut dyn Write,
) -> Result<(), CliError> {
    install::shell(dir, out)
}

pub(crate) fn install_terminfo_command(
    dir: Option<&std::path::Path>,
    out: &mut dyn Write,
) -> Result<(), CliError> {
    install::terminfo(dir, out)
}

pub(crate) fn version_command(out: &mut dyn Write) -> Result<(), CliError> {
    version::run(out)
}

pub(crate) fn daemon_command(cli: &Cli) -> Result<(), CliError> {
    daemon::run(cli)
}

pub(crate) fn remote_command(cli: &Cli, out: &mut dyn Write) -> Result<(), CliError> {
    let paths: TargetPaths = resolve(cli)?;
    let token = load_control_token(&paths.token)?;
    let mut client = IpcClient::connect(&paths.socket, &token, Capability::Control)?;
    if client.granted_capability() != Capability::Control {
        return Err(CliError::Ipc(IpcError::Denied {
            code: ErrorCode::Forbidden,
            message: "control capability not granted".into(),
        }));
    }
    match &cli.command {
        Command::List => panes::list(&mut client, out),
        Command::New {
            cols,
            rows,
            program,
            args,
        } => panes::new(&mut client, out, *cols, *rows, program, args),
        Command::Attach {
            pane,
            offset,
            max,
            follow,
        } => attach::run(&mut client, out, *pane, *offset, *max, *follow),
        Command::Send { pane, text } => panes::send(&mut client, *pane, text),
        Command::Resize { pane, cols, rows } => panes::resize(&mut client, *pane, *cols, *rows),
        Command::Close { pane } => panes::close(&mut client, *pane),
        Command::Shutdown => panes::shutdown(&mut client),
        Command::Daemon
        | Command::InstallShell { .. }
        | Command::InstallTerminfo { .. }
        | Command::Version
        | Command::Help => Err(CliError::Usage("command not handled remotely".into())),
    }
}

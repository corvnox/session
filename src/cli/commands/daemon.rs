// SPDX-License-Identifier: GPL-3.0-or-later

//! `daemon` command: spawn and wait for graceful stop.

use super::super::super::daemon::{Daemon, DaemonConfig};
use super::super::args::Cli;
use super::super::error::CliError;
use crate::persist::SessionPaths;

pub(crate) fn run(cli: &Cli) -> Result<(), CliError> {
    if cli.socket.is_some() || cli.token.is_some() {
        return Err(CliError::Usage(
            "--socket/--token are client options; use --state-dir for the daemon".into(),
        ));
    }
    let paths = match &cli.state_dir {
        Some(dir) => SessionPaths::with_root(dir),
        None => SessionPaths::from_env()?,
    };
    let handle = Daemon::spawn(DaemonConfig::new(paths))?;
    handle.wait()?;
    Ok(())
}

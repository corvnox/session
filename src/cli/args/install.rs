// SPDX-License-Identifier: GPL-3.0-or-later

//! Shell and terminfo install command argument parsing.

use std::path::PathBuf;

use super::command::Command;
use crate::cli::error::CliError;

pub(super) fn parse(args: &[String], shell: bool) -> Result<Command, CliError> {
    let dir = match args {
        [] => None,
        [dir] if !dir.is_empty() => Some(PathBuf::from(dir)),
        [_] => return Err(CliError::Usage("install directory is empty".into())),
        _ => {
            return Err(CliError::Usage(
                "install accepts at most one directory".into(),
            ));
        }
    };
    if shell {
        Ok(Command::InstallShell { dir })
    } else {
        Ok(Command::InstallTerminfo { dir })
    }
}

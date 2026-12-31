// SPDX-License-Identifier: GPL-3.0-or-later

//! `install-shell` and `install-terminfo` commands.

use std::io::Write;
use std::path::Path;

use super::super::super::shell::{
    InstallReport, default_shell_dir, default_terminfo_dir, install_shell, install_terminfo,
};
use super::super::error::CliError;

pub(super) fn shell(dir: Option<&Path>, out: &mut dyn Write) -> Result<(), CliError> {
    let dir = match dir {
        Some(path) => path.to_path_buf(),
        None => default_shell_dir()?,
    };
    let report = install_shell(&dir)?;
    write_report(&report, out)
}

pub(super) fn terminfo(dir: Option<&Path>, out: &mut dyn Write) -> Result<(), CliError> {
    let dir = match dir {
        Some(path) => path.to_path_buf(),
        None => default_terminfo_dir()?,
    };
    let report = install_terminfo(&dir)?;
    write_report(&report, out)
}

fn write_report(report: &InstallReport, out: &mut dyn Write) -> Result<(), CliError> {
    for line in report.lines() {
        writeln!(out, "{line}")?;
    }
    out.flush()?;
    Ok(())
}

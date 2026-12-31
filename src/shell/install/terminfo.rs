// SPDX-License-Identifier: GPL-3.0-or-later

//! Terminfo source and compiled-entry installer.

use std::path::Path;

use super::super::assets::TERMINFO_SOURCES;
use super::super::error::ShellError;
use super::destination;
use super::file::write_asset;
use super::report::InstallReport;

/// Installs terminfo sources and compiles them with `tic` when available.
pub fn install_terminfo(dir: &Path) -> Result<InstallReport, ShellError> {
    destination::prepare_destination(dir)?;
    let mut files = Vec::with_capacity(TERMINFO_SOURCES.len());
    for (name, content) in TERMINFO_SOURCES {
        files.push(write_asset(dir, name, content)?);
    }
    let mut notes = Vec::new();
    let mut tic_available = true;
    for (name, _) in TERMINFO_SOURCES {
        let source = dir.join(name);
        let status = std::process::Command::new("tic")
            .arg("-x")
            .arg("-o")
            .arg(dir)
            .arg(&source)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match status {
            Ok(status) if status.success() => {}
            Ok(_) => {
                return Err(ShellError::Install(format!("tic failed for {name}")));
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                tic_available = false;
                break;
            }
            Err(error) => return Err(ShellError::Io(error)),
        }
    }
    if tic_available {
        notes.push("compiled terminfo with tic".to_owned());
    } else {
        notes.push("tic not found; terminfo sources installed only".to_owned());
    }
    Ok(InstallReport::new(dir.to_path_buf(), files, notes))
}

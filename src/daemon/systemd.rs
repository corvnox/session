// SPDX-License-Identifier: GPL-3.0-or-later

//! Systemd user unit path helper and installer.

use std::path::{Path, PathBuf};

use crate::persist::{PersistError, secure};

use super::bounds::SYSTEMD_UNIT_TEMPLATE;
use super::error::DaemonError;

/// Resolves `~/.config/systemd/user/corvnox-session.service` (XDG aware).
pub fn systemd_unit_path() -> Result<PathBuf, DaemonError> {
    let base = match std::env::var_os("XDG_CONFIG_HOME") {
        Some(value) if Path::new(&value).is_absolute() => PathBuf::from(value),
        _ => match std::env::var_os("HOME") {
            Some(home) if !home.is_empty() => PathBuf::from(home).join(".config"),
            _ => return Err(DaemonError::Persist(PersistError::NoStateDir)),
        },
    };
    Ok(base
        .join("systemd")
        .join("user")
        .join("corvnox-session.service"))
}

/// Installs the user unit template into `dir` or the default user unit dir.
pub fn install_systemd_unit(dir: Option<&Path>) -> Result<PathBuf, DaemonError> {
    let path = match dir {
        Some(dir) => dir.join("corvnox-session.service"),
        None => systemd_unit_path()?,
    };
    let parent = path
        .parent()
        .ok_or(DaemonError::Persist(PersistError::NoStateDir))?;
    std::fs::create_dir_all(parent).map_err(PersistError::Io)?;
    secure::write_atomic(&path, SYSTEMD_UNIT_TEMPLATE.as_bytes(), 0o644)
        .map_err(PersistError::Io)?;
    Ok(path)
}

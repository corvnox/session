// SPDX-License-Identifier: GPL-3.0-or-later

//! Install destination validation and default user directories.

use std::path::{Path, PathBuf};

use super::super::error::ShellError;

const FORBIDDEN_ROOTS: &[&str] = &[
    "/etc", "/usr", "/bin", "/sbin", "/boot", "/dev", "/proc", "/sys", "/root", "/lib", "/lib64",
];

pub(super) fn prepare_destination(dir: &Path) -> Result<(), ShellError> {
    if dir.as_os_str().is_empty() {
        return Err(ShellError::InvalidDestination);
    }
    let absolute = if dir.is_absolute() {
        dir.to_path_buf()
    } else {
        std::env::current_dir()?.join(dir)
    };
    reject_system(&absolute)?;
    if dir.exists() {
        if !dir.is_dir() {
            return Err(ShellError::InvalidDestination);
        }
        if let Ok(canonical) = dir.canonicalize() {
            reject_system(&canonical)?;
        }
    }
    std::fs::create_dir_all(dir)?;
    Ok(())
}

fn reject_system(path: &Path) -> Result<(), ShellError> {
    for root in FORBIDDEN_ROOTS {
        let root = Path::new(root);
        if path == root || path.starts_with(root) {
            return Err(ShellError::InvalidDestination);
        }
    }
    Ok(())
}

/// Default shell integration directory (`$XDG_CONFIG_HOME/corvnox/shell`).
pub fn default_shell_dir() -> Result<PathBuf, ShellError> {
    let base = match std::env::var_os("XDG_CONFIG_HOME") {
        Some(path) if Path::new(&path).is_absolute() => PathBuf::from(path),
        _ => home()?.join(".config"),
    };
    Ok(base.join("corvnox").join("shell"))
}

/// Default terminfo directory (`$TERMINFO` or `$HOME/.terminfo`).
pub fn default_terminfo_dir() -> Result<PathBuf, ShellError> {
    if let Some(terminfo) = std::env::var_os("TERMINFO")
        && !terminfo.is_empty()
    {
        return Ok(PathBuf::from(terminfo));
    }
    Ok(home()?.join(".terminfo"))
}

fn home() -> Result<PathBuf, ShellError> {
    match std::env::var_os("HOME") {
        Some(home) if !home.is_empty() => Ok(PathBuf::from(home)),
        _ => Err(ShellError::InvalidDestination),
    }
}

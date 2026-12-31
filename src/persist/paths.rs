// SPDX-License-Identifier: GPL-3.0-or-later

//! XDG state paths for session state, socket and auth tokens.

use std::path::{Path, PathBuf};

use super::error::PersistError;
use super::secure;

/// Resolved corvnox state directory and its well-known files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionPaths {
    root: PathBuf,
}

impl SessionPaths {
    /// Resolves from `XDG_STATE_HOME` or `$HOME/.local/state`, appending `corvnox`.
    pub fn from_env() -> Result<Self, PersistError> {
        let xdg = std::env::var_os("XDG_STATE_HOME").map(PathBuf::from);
        let home = std::env::var_os("HOME").map(PathBuf::from);
        Self::resolve(xdg.as_deref(), home.as_deref())
    }

    /// Pure resolver: non-empty absolute `XDG_STATE_HOME` wins over home fallback.
    pub fn resolve(xdg: Option<&Path>, home: Option<&Path>) -> Result<Self, PersistError> {
        let base = match xdg {
            Some(path) if !path.as_os_str().is_empty() && path.is_absolute() => path.to_path_buf(),
            _ => {
                let home = home.ok_or(PersistError::NoStateDir)?;
                if home.as_os_str().is_empty() || !home.is_absolute() {
                    return Err(PersistError::NoStateDir);
                }
                home.join(".local").join("state")
            }
        };
        Ok(Self {
            root: base.join("corvnox"),
        })
    }

    /// Builds paths rooted at an explicit directory (primarily tests).
    #[must_use]
    pub fn with_root(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// State directory root.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Serialized session/daemon state file.
    #[must_use]
    pub fn state_file(&self) -> PathBuf {
        self.root.join("session.state")
    }

    /// Local Unix IPC socket path.
    #[must_use]
    pub fn socket_file(&self) -> PathBuf {
        self.root.join("session.sock")
    }

    /// Auth token file (`0600`).
    #[must_use]
    pub fn auth_file(&self) -> PathBuf {
        self.root.join("auth.tokens")
    }

    /// Creates the state directory with private permissions.
    pub fn ensure_root(&self) -> Result<(), PersistError> {
        secure::create_dir_private(&self.root).map_err(PersistError::from)
    }
}

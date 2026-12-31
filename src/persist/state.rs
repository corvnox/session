// SPDX-License-Identifier: GPL-3.0-or-later

//! Persisted session load/save with bounded atomic `0600` writes.

use std::path::Path;

use super::codec::{MAX_STATE_BYTES, PersistedSession};
use super::error::PersistError;
use super::paths::SessionPaths;
use super::secure;

impl PersistedSession {
    /// Saves the state atomically with mode `0600`.
    pub fn save(&self, path: &Path) -> Result<(), PersistError> {
        let text = super::codec::serialize_session(self)?;
        secure::write_atomic(path, text.as_bytes(), 0o600)?;
        Ok(())
    }

    /// Saves to the resolved state file inside `paths`.
    pub fn save_to_paths(&self, paths: &SessionPaths) -> Result<(), PersistError> {
        paths.ensure_root()?;
        self.save(&paths.state_file())
    }

    /// Loads and validates state from `path`, rejecting corrupt/oversized files.
    pub fn load(path: &Path) -> Result<Self, PersistError> {
        let bytes = secure::read_bounded(path, MAX_STATE_BYTES)?;
        let text = String::from_utf8(bytes)
            .map_err(|_| PersistError::Corrupt("state is not UTF-8".into()))?;
        super::codec::parse_session(&text, MAX_STATE_BYTES)
    }
}

/// Convenience loader for a state file path.
pub fn load_state(path: &Path) -> Result<PersistedSession, PersistError> {
    PersistedSession::load(path)
}

// SPDX-License-Identifier: GPL-3.0-or-later

//! Persisted session model and validation.

use std::collections::BTreeSet;

use super::bounds::{MAX_ARGS, MAX_FIELD_BYTES, MAX_PROGRAM_BYTES, MAX_RECORDS, STATE_VERSION};
use crate::layout::{Layout, MAX_PANES};
use crate::persist::error::PersistError;

/// Persisted metadata for one pane.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaneRecord {
    /// Pane identifier.
    pub id: u32,
    /// Owning client identity.
    pub owner: u64,
    /// Terminal columns.
    pub cols: u16,
    /// Terminal rows.
    pub rows: u16,
    /// Spawned program.
    pub program: String,
    /// Program arguments.
    pub args: Vec<String>,
    /// Optional working directory.
    pub cwd: Option<String>,
}

/// Complete persisted daemon/session state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersistedSession {
    /// Format version.
    pub version: u32,
    /// Tab and split layout.
    pub layout: Layout,
    /// Pane spawn metadata.
    pub panes: Vec<PaneRecord>,
}

impl PersistedSession {
    /// Validates version, layout, record bounds and unique pane ids.
    pub fn validate(&self) -> Result<(), PersistError> {
        if self.version != STATE_VERSION {
            return Err(PersistError::Corrupt("unsupported state version".into()));
        }
        self.layout
            .validate()
            .map_err(|error| PersistError::Corrupt(error.to_string()))?;
        if self.panes.len() > MAX_RECORDS || self.panes.len() > MAX_PANES {
            return Err(PersistError::Corrupt("too many pane records".into()));
        }
        let mut ids = BTreeSet::new();
        for pane in &self.panes {
            validate_record(pane, &mut ids)?;
        }
        Ok(())
    }
}

fn validate_record(pane: &PaneRecord, ids: &mut BTreeSet<u32>) -> Result<(), PersistError> {
    if pane.id == 0 || !ids.insert(pane.id) {
        return Err(PersistError::Corrupt("invalid or duplicate pane id".into()));
    }
    if pane.cols == 0 || pane.rows == 0 {
        return Err(PersistError::Corrupt("zero pane dimension".into()));
    }
    if pane.program.is_empty() || pane.program.len() > MAX_PROGRAM_BYTES {
        return Err(PersistError::Corrupt("invalid program".into()));
    }
    if pane.args.len() > MAX_ARGS || pane.args.iter().any(|arg| arg.len() > MAX_FIELD_BYTES) {
        return Err(PersistError::Corrupt("invalid pane arguments".into()));
    }
    if let Some(cwd) = &pane.cwd
        && (cwd.is_empty() || cwd.len() > MAX_FIELD_BYTES)
    {
        return Err(PersistError::Corrupt("invalid cwd".into()));
    }
    Ok(())
}

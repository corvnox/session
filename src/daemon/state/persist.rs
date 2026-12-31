// SPDX-License-Identifier: GPL-3.0-or-later

//! State conversion, restore and atomic persistence.

use std::path::Path;

use super::super::error::DaemonError;
use super::model::SessionState;
use super::spawn::spawn_managed;
use crate::persist::{PaneRecord, PersistedSession, STATE_VERSION, SessionPaths};

impl SessionState {
    /// Converts live state into persisted layout plus spawn records.
    pub(crate) fn to_persisted(&self) -> PersistedSession {
        let panes = self
            .panes
            .iter()
            .map(|(&id, managed)| PaneRecord {
                id,
                owner: managed.owner,
                cols: managed.cols,
                rows: managed.rows,
                program: managed.program.clone(),
                args: managed.args.clone(),
                cwd: managed.cwd.clone(),
            })
            .collect();
        PersistedSession {
            version: STATE_VERSION,
            layout: self.layout.clone(),
            panes,
        }
    }

    /// Restores panes from a persisted session, spawning each recorded command.
    pub(crate) fn restore(
        session: PersistedSession,
        output_limit: usize,
    ) -> Result<Self, DaemonError> {
        let mut state = Self {
            layout: session.layout,
            panes: Default::default(),
            next_id: 1,
            output_limit: output_limit.max(1),
        };
        for record in session.panes {
            let managed = spawn_managed(
                &record.program,
                &record.args,
                record.cwd.as_deref(),
                record.cols,
                record.rows,
                record.owner,
                state.output_limit,
            )?;
            let next = state.next_id.max(record.id.saturating_add(1));
            state.next_id = next;
            state.panes.insert(record.id, managed);
        }
        Ok(state)
    }

    /// Loads persisted state or returns an empty state on absence/corruption.
    pub(crate) fn load_or_empty(path: &Path, output_limit: usize) -> Self {
        match PersistedSession::load(path) {
            Ok(session) => match Self::restore(session, output_limit) {
                Ok(state) => state,
                Err(_) => Self::new(output_limit),
            },
            Err(_) => Self::new(output_limit),
        }
    }

    /// Saves current state atomically to the resolved state file.
    pub(crate) fn save_to(&self, paths: &SessionPaths) -> Result<(), DaemonError> {
        self.to_persisted().save_to_paths(paths)?;
        Ok(())
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane creation, ownership lookup and closing.

use crate::ipc::ErrorCode;
use crate::ipc::payload::NewSpec;
use crate::layout::MAX_PANES;

use super::model::SessionState;
use super::spawn::spawn_managed;

impl SessionState {
    /// Spawns a pane owned by `owner` and adds it to the layout.
    pub(crate) fn create_pane(&mut self, spec: NewSpec, owner: u64) -> Result<u32, ErrorCode> {
        if self.panes.len() >= MAX_PANES || self.next_id == 0 {
            return Err(ErrorCode::TooLarge);
        }
        let id = self.next_id;
        let managed = spawn_managed(
            &spec.program,
            &spec.args,
            None,
            spec.cols,
            spec.rows,
            owner,
            self.output_limit,
        )
        .map_err(|_| ErrorCode::Internal)?;
        self.layout.add_pane(id).map_err(|_| ErrorCode::Internal)?;
        self.panes.insert(id, managed);
        self.next_id = id.saturating_add(1);
        Ok(id)
    }

    /// Returns the owner id of a pane, if present.
    pub(crate) fn owner_of(&self, pane: u32) -> Option<u64> {
        self.panes.get(&pane).map(|managed| managed.owner)
    }

    /// Closes a pane, kills its child and removes it from the layout.
    pub(crate) fn close_pane(&mut self, pane: u32) -> Result<(), ErrorCode> {
        let mut managed = self.panes.remove(&pane).ok_or(ErrorCode::NotFound)?;
        let _ = managed.pane.kill();
        let _ = managed.pane.wait();
        self.layout.remove_pane(pane);
        Ok(())
    }
}

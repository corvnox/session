// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane list, output snapshot, input, resize and buffer pumping.

use crate::error::SessionError;
use crate::ipc::ErrorCode;
use crate::ipc::payload::{OutputChunk, PaneInfo};

use super::model::SessionState;

impl SessionState {
    /// Returns metadata rows for all panes.
    pub(crate) fn list(&self) -> Vec<PaneInfo> {
        self.panes
            .iter()
            .map(|(&id, managed)| PaneInfo {
                id,
                cols: managed.cols,
                rows: managed.rows,
                owner: managed.owner,
                alive: managed.alive,
                buffered: managed.output.buffered_len(),
                base_offset: managed.output.base_offset(),
                end_offset: managed.output.end_offset(),
            })
            .collect()
    }

    /// Returns a bounded output snapshot for one pane.
    pub(crate) fn snapshot(
        &self,
        pane: u32,
        offset: u64,
        max: usize,
    ) -> Result<OutputChunk, ErrorCode> {
        let managed = self.panes.get(&pane).ok_or(ErrorCode::NotFound)?;
        Ok(managed.output.snapshot(offset, max))
    }

    /// Writes raw input bytes to a pane with pending-input backpressure.
    pub(crate) fn write_input(&mut self, pane: u32, bytes: &[u8]) -> Result<(), ErrorCode> {
        let managed = self.panes.get_mut(&pane).ok_or(ErrorCode::NotFound)?;
        managed
            .pane
            .send_protocol_reply(bytes)
            .map_err(|error| match error {
                SessionError::InputBackpressure { .. } => ErrorCode::Backpressure,
                _ => ErrorCode::Internal,
            })
    }

    /// Resizes a pane and records its new dimensions.
    pub(crate) fn resize(&mut self, pane: u32, cols: u16, rows: u16) -> Result<(), ErrorCode> {
        let managed = self.panes.get_mut(&pane).ok_or(ErrorCode::NotFound)?;
        managed
            .pane
            .resize(cols, rows)
            .map_err(|_| ErrorCode::Internal)?;
        managed.cols = cols;
        managed.rows = rows;
        Ok(())
    }
}

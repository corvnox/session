// SPDX-License-Identifier: GPL-3.0-or-later

//! Background pumping of all panes into bounded output buffers.

use super::model::SessionState;

impl SessionState {
    /// Pumps all panes once, appending output to bounded per-pane buffers.
    pub(crate) fn pump_all(&mut self) {
        let mut raw = Vec::new();
        for managed in self.panes.values_mut() {
            match managed.pane.pump_with_output(&mut raw) {
                Ok(report) => {
                    if !raw.is_empty() {
                        managed.output.append(&raw);
                    }
                    if report.exit.is_some() {
                        managed.alive = false;
                    }
                }
                Err(_) => managed.alive = false,
            }
        }
    }
}

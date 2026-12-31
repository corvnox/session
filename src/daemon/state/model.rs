// SPDX-License-Identifier: GPL-3.0-or-later

//! In-memory daemon session model.

use std::collections::BTreeMap;

use crate::daemon::output::OutputBuffer;
use crate::layout::Layout;
use crate::pane::Pane;

pub(crate) struct ManagedPane {
    pub(crate) pane: Pane,
    pub(crate) owner: u64,
    pub(crate) program: String,
    pub(crate) args: Vec<String>,
    pub(crate) cwd: Option<String>,
    pub(crate) cols: u16,
    pub(crate) rows: u16,
    pub(crate) output: OutputBuffer,
    pub(crate) alive: bool,
}

pub(crate) struct SessionState {
    pub(crate) layout: Layout,
    pub(crate) panes: BTreeMap<u32, ManagedPane>,
    pub(crate) next_id: u32,
    pub(crate) output_limit: usize,
}

impl SessionState {
    pub(crate) fn new(output_limit: usize) -> Self {
        Self {
            layout: Layout::empty(),
            panes: BTreeMap::new(),
            next_id: 1,
            output_limit: output_limit.max(1),
        }
    }
}

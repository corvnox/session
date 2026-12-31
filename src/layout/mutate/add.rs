// SPDX-License-Identifier: GPL-3.0-or-later

//! Adding panes to a layout as new tabs or horizontal splits.

use super::super::bounds::{LAYOUT_VERSION, MAX_PANES, MAX_TABS};
use super::super::error::LayoutError;
use super::super::model::{Layout, PaneNode, Tab};
use super::tree::{count_panes, insert_beside, tab_contains};

impl Layout {
    /// Creates an empty layout with the current format version.
    #[must_use]
    pub fn empty() -> Self {
        Self {
            version: LAYOUT_VERSION,
            active_tab: 0,
            tabs: Vec::new(),
        }
    }

    /// Adds a pane as a new tab and makes it active.
    pub fn add_pane(&mut self, pane_id: u32) -> Result<(), LayoutError> {
        if self.tabs.len() >= MAX_TABS || pane_id == 0 {
            return Err(LayoutError::invalid("tab limit or invalid pane id"));
        }
        if self.tabs.iter().any(|tab| tab_contains(&tab.root, pane_id)) {
            return Err(LayoutError::invalid("pane already in layout"));
        }
        let next_id = self
            .tabs
            .iter()
            .map(|tab| tab.id)
            .max()
            .unwrap_or(0)
            .saturating_add(1);
        self.tabs.push(Tab {
            id: next_id,
            title: None,
            active_pane: Some(pane_id),
            root: PaneNode::Leaf(pane_id),
        });
        self.active_tab = self.tabs.len() - 1;
        self.validate()
    }

    /// Adds a pane beside another pane in its tab using a horizontal split.
    pub fn split_pane(&mut self, target: u32, pane_id: u32) -> Result<(), LayoutError> {
        if pane_id == 0 || self.tabs.iter().any(|tab| tab_contains(&tab.root, pane_id)) {
            return Err(LayoutError::invalid("pane already in layout"));
        }
        if count_panes(&self.tabs) >= MAX_PANES {
            return Err(LayoutError::invalid("too many panes"));
        }
        let tab = self
            .tabs
            .iter_mut()
            .find(|tab| tab_contains(&tab.root, target))
            .ok_or_else(|| LayoutError::invalid("target pane not found"))?;
        let old = std::mem::replace(&mut tab.root, PaneNode::Leaf(0));
        tab.root = insert_beside(old, target, pane_id)
            .ok_or_else(|| LayoutError::invalid("target pane not found"))?;
        tab.active_pane = Some(pane_id);
        self.validate()
    }
}

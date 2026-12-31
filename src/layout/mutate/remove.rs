// SPDX-License-Identifier: GPL-3.0-or-later

//! Removing panes from a layout with split and tab collapsing.

use super::super::model::{Layout, PaneNode};
use super::tree::{first_pane, remove_node};

impl Layout {
    /// Removes a pane leaf, collapsing empty splits and tabs.
    pub fn remove_pane(&mut self, pane_id: u32) {
        self.tabs.retain_mut(|tab| {
            let old = std::mem::replace(&mut tab.root, PaneNode::Leaf(0));
            let Some(root) = remove_node(old, pane_id) else {
                return false;
            };
            tab.root = root;
            if tab.active_pane == Some(pane_id) {
                tab.active_pane = first_pane(&tab.root);
            }
            true
        });
        if self.tabs.is_empty() {
            self.active_tab = 0;
        } else if self.active_tab >= self.tabs.len() {
            self.active_tab = self.tabs.len() - 1;
        }
    }
}

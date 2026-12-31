// SPDX-License-Identifier: GPL-3.0-or-later

//! Structural layout validation with hard bounds.

use std::collections::BTreeSet;

use super::bounds::{
    LAYOUT_VERSION, MAX_PANES, MAX_SPLIT_CHILDREN, MAX_TABS, MAX_TREE_DEPTH, MAX_WEIGHT, MIN_WEIGHT,
};
use super::error::LayoutError;
use super::model::{Layout, PaneNode, Tab};

impl Layout {
    /// Validates version, tab/pane counts, uniqueness, weights and depth.
    pub fn validate(&self) -> Result<(), LayoutError> {
        if self.version != LAYOUT_VERSION {
            return Err(LayoutError::invalid("unsupported version"));
        }
        if self.tabs.len() > MAX_TABS {
            return Err(LayoutError::invalid("too many tabs"));
        }
        if self.tabs.is_empty() {
            if self.active_tab != 0 {
                return Err(LayoutError::invalid("active tab out of range"));
            }
            return Ok(());
        }
        if self.active_tab >= self.tabs.len() {
            return Err(LayoutError::invalid("active tab out of range"));
        }
        let mut tab_ids = BTreeSet::new();
        let mut pane_ids = BTreeSet::new();
        for tab in &self.tabs {
            validate_tab(tab, &mut tab_ids, &mut pane_ids)?;
        }
        if pane_ids.len() > MAX_PANES {
            return Err(LayoutError::invalid("too many panes"));
        }
        Ok(())
    }
}

fn validate_tab(
    tab: &Tab,
    tab_ids: &mut BTreeSet<u32>,
    pane_ids: &mut BTreeSet<u32>,
) -> Result<(), LayoutError> {
    if !tab_ids.insert(tab.id) {
        return Err(LayoutError::invalid("duplicate tab id"));
    }
    if let Some(title) = &tab.title
        && title.len() > super::bounds::MAX_TITLE_BYTES
    {
        return Err(LayoutError::invalid("title too long"));
    }
    let mut local = BTreeSet::new();
    validate_node(&tab.root, 1, pane_ids, &mut local)?;
    if let Some(active) = tab.active_pane
        && !local.contains(&active)
    {
        return Err(LayoutError::invalid("active pane not in tab"));
    }
    Ok(())
}

fn validate_node(
    node: &PaneNode,
    depth: usize,
    pane_ids: &mut BTreeSet<u32>,
    local: &mut BTreeSet<u32>,
) -> Result<(), LayoutError> {
    if depth > MAX_TREE_DEPTH {
        return Err(LayoutError::invalid("split tree too deep"));
    }
    match node {
        PaneNode::Leaf(pane) => {
            if *pane == 0 || !pane_ids.insert(*pane) || !local.insert(*pane) {
                return Err(LayoutError::invalid("invalid or duplicate pane id"));
            }
            Ok(())
        }
        PaneNode::Split(split) => {
            if split.children.len() < 2 || split.children.len() > MAX_SPLIT_CHILDREN {
                return Err(LayoutError::invalid("invalid split child count"));
            }
            for child in &split.children {
                if child.weight < MIN_WEIGHT || child.weight > MAX_WEIGHT {
                    return Err(LayoutError::invalid("weight out of range"));
                }
                validate_node(&child.node, depth + 1, pane_ids, local)?;
            }
            Ok(())
        }
    }
}

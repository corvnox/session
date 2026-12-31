// SPDX-License-Identifier: GPL-3.0-or-later

//! Split-tree traversal and structural edit helpers.

use super::super::model::{PaneNode, SplitChild, SplitNode, Tab};

pub(super) fn tab_contains(root: &PaneNode, pane_id: u32) -> bool {
    match root {
        PaneNode::Leaf(id) => *id == pane_id,
        PaneNode::Split(split) => split
            .children
            .iter()
            .any(|child| tab_contains(&child.node, pane_id)),
    }
}

pub(super) fn count_panes(tabs: &[Tab]) -> usize {
    tabs.iter().map(|tab| count_node(&tab.root)).sum()
}

fn count_node(node: &PaneNode) -> usize {
    match node {
        PaneNode::Leaf(_) => 1,
        PaneNode::Split(split) => split
            .children
            .iter()
            .map(|child| count_node(&child.node))
            .sum(),
    }
}

pub(super) fn insert_beside(node: PaneNode, target: u32, pane_id: u32) -> Option<PaneNode> {
    match node {
        PaneNode::Leaf(id) if id == target => Some(PaneNode::Split(SplitNode {
            direction: super::super::model::Direction::Horizontal,
            children: vec![
                SplitChild {
                    weight: 50,
                    node: PaneNode::Leaf(target),
                },
                SplitChild {
                    weight: 50,
                    node: PaneNode::Leaf(pane_id),
                },
            ],
        })),
        PaneNode::Leaf(id) => Some(PaneNode::Leaf(id)),
        PaneNode::Split(mut split) => {
            let mut found = false;
            for child in &mut split.children {
                if !found {
                    let old = std::mem::replace(&mut child.node, PaneNode::Leaf(0));
                    if tab_contains(&old, target) {
                        child.node = insert_beside(old, target, pane_id)?;
                        found = true;
                    } else {
                        child.node = old;
                    }
                }
            }
            found.then_some(PaneNode::Split(split))
        }
    }
}

pub(super) fn remove_node(node: PaneNode, pane_id: u32) -> Option<PaneNode> {
    match node {
        PaneNode::Leaf(id) => (id != pane_id).then_some(PaneNode::Leaf(id)),
        PaneNode::Split(mut split) => {
            split.children = split
                .children
                .into_iter()
                .filter_map(|mut child| {
                    child.node = remove_node(child.node, pane_id)?;
                    Some(child)
                })
                .collect();
            match split.children.len() {
                0 => None,
                1 => split.children.pop().map(|child| child.node),
                _ => Some(PaneNode::Split(split)),
            }
        }
    }
}

pub(super) fn first_pane(node: &PaneNode) -> Option<u32> {
    match node {
        PaneNode::Leaf(id) => (*id != 0).then_some(*id),
        PaneNode::Split(split) => split
            .children
            .iter()
            .find_map(|child| first_pane(&child.node)),
    }
}

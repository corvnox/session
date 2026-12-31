// SPDX-License-Identifier: GPL-3.0-or-later

//! Deterministic line serialization for layouts.

use super::model::{Layout, PaneNode, Tab};
use crate::percent::encode_token;

/// Serializes a validated layout into the bounded line format.
#[must_use]
pub fn serialize(layout: &Layout) -> String {
    let mut out = String::new();
    out.push_str("corvnox-layout ");
    out.push_str(&layout.version.to_string());
    out.push('\n');
    out.push_str(&format!("active {}\n", layout.active_tab));
    for tab in &layout.tabs {
        write_tab(tab, &mut out);
    }
    out
}

fn write_tab(tab: &Tab, out: &mut String) {
    let active = match tab.active_pane {
        Some(id) => id.to_string(),
        None => "-".to_owned(),
    };
    let title = match &tab.title {
        Some(text) => format!("={}", encode_token(text.as_bytes())),
        None => "-".to_owned(),
    };
    out.push_str(&format!("tab {} {} {}\n", tab.id, active, title));
    write_node(&tab.root, out);
}

fn write_node(node: &PaneNode, out: &mut String) {
    match node {
        PaneNode::Leaf(pane) => {
            out.push_str(&format!("leaf {pane}\n"));
        }
        PaneNode::Split(split) => {
            let direction = match split.direction {
                super::model::Direction::Horizontal => 'h',
                super::model::Direction::Vertical => 'v',
            };
            out.push_str(&format!("split {direction} {}\n", split.children.len()));
            for child in &split.children {
                out.push_str(&format!("child {}\n", child.weight));
                write_node(&child.node, out);
            }
        }
    }
}

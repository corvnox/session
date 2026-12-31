// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_session::layout::{
    Direction, Layout, PaneNode, SplitChild, SplitNode, Tab, deserialize, serialize,
};

fn split_layout(depth: usize) -> Layout {
    let mut node = PaneNode::Leaf(1);
    for level in 2..=depth {
        node = PaneNode::Split(SplitNode {
            direction: Direction::Vertical,
            children: vec![
                SplitChild {
                    weight: 1,
                    node: PaneNode::Leaf(level as u32),
                },
                SplitChild { weight: 1, node },
            ],
        });
    }
    Layout {
        version: 1,
        active_tab: 0,
        tabs: vec![Tab {
            id: 1,
            title: None,
            active_pane: Some(1),
            root: node,
        }],
    }
}

#[test]
fn layout_rejects_invalid_weights_depth_and_duplicates() {
    let mut layout = Layout::empty();
    layout.add_pane(1).unwrap();
    layout.split_pane(1, 2).unwrap();
    if let PaneNode::Split(split) = &mut layout.tabs[0].root {
        split.children[0].weight = 0;
    }
    assert!(layout.validate().is_err());
    if let PaneNode::Split(split) = &mut layout.tabs[0].root {
        split.children[0].weight = 1001;
    }
    assert!(layout.validate().is_err());
    if let PaneNode::Split(split) = &mut layout.tabs[0].root {
        split.children[0].weight = 50;
    }
    layout.tabs.push(Tab {
        id: 9,
        title: None,
        active_pane: None,
        root: PaneNode::Leaf(1),
    });
    assert!(layout.validate().is_err());
    assert!(split_layout(16).validate().is_ok());
    assert!(split_layout(17).validate().is_err());
}

#[test]
fn layout_deserialize_rejects_malformed_and_oversized_input() {
    assert!(deserialize("wrong", 1024).is_err());
    assert!(deserialize("corvnox-layout 1\nactive 5\n", 1024).is_err());
    assert!(deserialize("corvnox-layout 1\nactive 0\nleaf 1\n", 1024).is_err());
    let text = "x".repeat(2048);
    assert!(deserialize(&text, 1024).is_err());
    let bad_title = "corvnox-layout 1\nactive 0\ntab 1 1 =%ZZ\nleaf 1\n";
    assert!(deserialize(bad_title, 1024).is_err());
}

#[test]
fn layout_serialize_rejects_invalid_layout() {
    let mut layout = Layout::empty();
    layout.version = 99;
    assert!(serialize(&layout).is_err());
}

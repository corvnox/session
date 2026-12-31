// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_session::layout::{
    Direction, Layout, PaneNode, SplitChild, SplitNode, Tab, deserialize, serialize,
};

fn sample_layout() -> Layout {
    Layout {
        version: 1,
        active_tab: 1,
        tabs: vec![
            Tab {
                id: 1,
                title: Some("main tab %\n".into()),
                active_pane: Some(10),
                root: PaneNode::Split(SplitNode {
                    direction: Direction::Horizontal,
                    children: vec![
                        SplitChild {
                            weight: 30,
                            node: PaneNode::Leaf(10),
                        },
                        SplitChild {
                            weight: 70,
                            node: PaneNode::Split(SplitNode {
                                direction: Direction::Vertical,
                                children: vec![
                                    SplitChild {
                                        weight: 1,
                                        node: PaneNode::Leaf(11),
                                    },
                                    SplitChild {
                                        weight: 999,
                                        node: PaneNode::Leaf(12),
                                    },
                                ],
                            }),
                        },
                    ],
                }),
            },
            Tab {
                id: 2,
                title: None,
                active_pane: Some(20),
                root: PaneNode::Leaf(20),
            },
        ],
    }
}

#[test]
fn layout_serialization_roundtrip_preserves_tree_and_titles() {
    let layout = sample_layout();
    layout.validate().unwrap();
    let text = serialize(&layout).unwrap();
    assert!(text.contains("corvnox-layout 1"));
    let parsed = deserialize(&text, 64 * 1024).unwrap();
    assert_eq!(parsed, layout);
    assert_eq!(serialize(&parsed).unwrap(), text);
}

#[test]
fn layout_mutations_add_split_and_collapse() {
    let mut layout = Layout::empty();
    layout.add_pane(1).unwrap();
    layout.add_pane(2).unwrap();
    layout.remove_pane(1);
    assert_eq!(layout.tabs.len(), 1);
    layout.split_pane(2, 3).unwrap();
    match &layout.tabs[0].root {
        PaneNode::Split(split) => {
            assert_eq!(split.direction, Direction::Horizontal);
            assert_eq!(split.children.len(), 2);
            assert_eq!(split.children[0].weight, 50);
        }
        PaneNode::Leaf(_) => panic!("expected split"),
    }
    layout.remove_pane(3);
    assert_eq!(layout.tabs[0].root, PaneNode::Leaf(2));
    layout.remove_pane(2);
    assert!(layout.tabs.is_empty());
    assert_eq!(layout.active_tab, 0);
}

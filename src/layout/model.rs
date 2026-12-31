// SPDX-License-Identifier: GPL-3.0-or-later

//! Layout data types: tabs own a binary/weighted split tree of panes.

/// Complete session layout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    /// Layout format version.
    pub version: u32,
    /// Index of the active tab in `tabs`.
    pub active_tab: usize,
    /// Tabs in display order.
    pub tabs: Vec<Tab>,
}

/// One tab with an optional title and active pane marker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tab {
    /// Stable tab identifier.
    pub id: u32,
    /// Optional user title.
    pub title: Option<String>,
    /// Active pane in this tab, when any.
    pub active_pane: Option<u32>,
    /// Root split-tree node.
    pub root: PaneNode,
}

/// Split-tree node: either a pane leaf or a directional split.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PaneNode {
    /// Pane leaf holding a pane identifier.
    Leaf(u32),
    /// Directional split of two or more child nodes.
    Split(SplitNode),
}

/// Direction of a split's children.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Children placed side by side.
    Horizontal,
    /// Children stacked vertically.
    Vertical,
}

/// Weighted directional split.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitNode {
    /// Split orientation.
    pub direction: Direction,
    /// Ordered child nodes with relative weights.
    pub children: Vec<SplitChild>,
}

/// One weighted child inside a split.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitChild {
    /// Relative size weight.
    pub weight: u16,
    /// Nested node.
    pub node: PaneNode,
}

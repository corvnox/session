// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded tab and pane split-tree layout model.

mod bounds;
mod codec;
mod error;
mod model;
mod mutate;
mod parse;
mod serialize;
mod validate;

pub use bounds::{
    LAYOUT_VERSION, MAX_LAYOUT_BYTES, MAX_PANES, MAX_SPLIT_CHILDREN, MAX_TABS, MAX_TREE_DEPTH,
    MAX_WEIGHT, MIN_WEIGHT,
};
pub use codec::{deserialize, serialize};
pub use error::LayoutError;
pub use model::{Direction, Layout, PaneNode, SplitChild, SplitNode, Tab};

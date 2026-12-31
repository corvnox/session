// SPDX-License-Identifier: GPL-3.0-or-later

//! Hard bounds applied to layouts and their persisted representation.

/// Layout format version written by the serializer.
pub const LAYOUT_VERSION: u32 = 1;
/// Maximum serialized layout size in bytes.
pub const MAX_LAYOUT_BYTES: usize = 64 * 1024;
/// Maximum number of tabs in a layout.
pub const MAX_TABS: usize = 32;
/// Maximum total pane leaves across all tabs.
pub const MAX_PANES: usize = 64;
/// Maximum split-tree depth.
pub const MAX_TREE_DEPTH: usize = 16;
/// Maximum children in one split node.
pub const MAX_SPLIT_CHILDREN: usize = 16;
/// Minimum split weight.
pub const MIN_WEIGHT: u16 = 1;
/// Maximum split weight.
pub const MAX_WEIGHT: u16 = 1000;
/// Maximum persisted tab title bytes.
pub const MAX_TITLE_BYTES: usize = 512;

// SPDX-License-Identifier: GPL-3.0-or-later

//! Recursive split-tree parser bounded by depth and child count.

use super::super::bounds::{MAX_SPLIT_CHILDREN, MAX_TREE_DEPTH};
use super::super::error::LayoutError;
use super::super::model::{Direction, PaneNode, SplitChild, SplitNode};
use super::cursor::Cursor;

pub(super) fn parse_node(cursor: &mut Cursor<'_>, depth: usize) -> Result<PaneNode, LayoutError> {
    if depth > MAX_TREE_DEPTH {
        return Err(LayoutError::invalid("split tree too deep"));
    }
    let line = cursor.next_line()?;
    let fields: Vec<&str> = line.split_whitespace().collect();
    match fields.as_slice() {
        ["leaf", pane] => Ok(PaneNode::Leaf(Cursor::parse_u32(pane)?)),
        ["split", direction, count] => {
            let direction = parse_direction(direction)?;
            let count = Cursor::parse_u16(count)?;
            let count = usize::from(count);
            if !(2..=MAX_SPLIT_CHILDREN).contains(&count) {
                return Err(LayoutError::invalid("invalid split child count"));
            }
            let mut children = Vec::with_capacity(count);
            for _ in 0..count {
                let line = cursor.next_line()?;
                let fields: Vec<&str> = line.split_whitespace().collect();
                let ["child", weight] = fields.as_slice() else {
                    return Err(LayoutError::malformed("expected child weight"));
                };
                let weight = Cursor::parse_u16(weight)?;
                let node = parse_node(cursor, depth + 1)?;
                children.push(SplitChild { weight, node });
            }
            Ok(PaneNode::Split(SplitNode {
                direction,
                children,
            }))
        }
        _ => Err(LayoutError::malformed("expected leaf or split")),
    }
}

fn parse_direction(token: &str) -> Result<Direction, LayoutError> {
    match token {
        "h" => Ok(Direction::Horizontal),
        "v" => Ok(Direction::Vertical),
        _ => Err(LayoutError::malformed("invalid split direction")),
    }
}

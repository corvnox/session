// SPDX-License-Identifier: GPL-3.0-or-later

//! Root layout parser for version, active tab and tab records.

use super::super::bounds::{LAYOUT_VERSION, MAX_LAYOUT_BYTES, MAX_TITLE_BYTES};
use super::super::error::LayoutError;
use super::super::model::{Layout, Tab};
use super::cursor::Cursor;
use super::node::parse_node;
use crate::percent::decode_token;

pub fn parse_layout(input: &str, max_bytes: usize) -> Result<Layout, LayoutError> {
    if input.len() > max_bytes.min(MAX_LAYOUT_BYTES) {
        return Err(LayoutError::TooLarge);
    }
    let mut cursor = Cursor::new(input)?;
    let header = cursor.next_line()?;
    let header_fields: Vec<&str> = header.split_whitespace().collect();
    let ["corvnox-layout", version] = header_fields.as_slice() else {
        return Err(LayoutError::malformed("invalid layout header"));
    };
    if Cursor::parse_u32(version)? != LAYOUT_VERSION {
        return Err(LayoutError::invalid("unsupported version"));
    }
    let active = cursor.next_line()?;
    let active_fields: Vec<&str> = active.split_whitespace().collect();
    let ["active", index] = active_fields.as_slice() else {
        return Err(LayoutError::malformed("expected active tab"));
    };
    let active_tab = Cursor::parse_u32(index)? as usize;
    let mut tabs = Vec::new();
    while !cursor.is_done() {
        let line = cursor.next_line()?;
        let fields: Vec<&str> = line.split_whitespace().collect();
        let ["tab", id, active_pane, title] = fields.as_slice() else {
            return Err(LayoutError::malformed("invalid tab line"));
        };
        let tab = Tab {
            id: Cursor::parse_u32(id)?,
            title: parse_title(title)?,
            active_pane: parse_active(active_pane)?,
            root: parse_node(&mut cursor, 1)?,
        };
        tabs.push(tab);
    }
    let layout = Layout {
        version: LAYOUT_VERSION,
        active_tab,
        tabs,
    };
    layout.validate()?;
    Ok(layout)
}

fn parse_active(token: &str) -> Result<Option<u32>, LayoutError> {
    if token == "-" {
        Ok(None)
    } else {
        Cursor::parse_u32(token).map(Some)
    }
}

fn parse_title(token: &str) -> Result<Option<String>, LayoutError> {
    if token == "-" {
        return Ok(None);
    }
    let encoded = token
        .strip_prefix('=')
        .ok_or_else(|| LayoutError::malformed("invalid title token"))?;
    let title = decode_token(encoded, MAX_TITLE_BYTES)
        .map_err(|_| LayoutError::malformed("invalid title encoding"))?;
    Ok(Some(title))
}

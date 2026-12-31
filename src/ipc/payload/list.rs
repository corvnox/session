// SPDX-License-Identifier: GPL-3.0-or-later

//! List-response pane metadata codec.

use super::super::bounds::MAX_RESPONSE_BYTES;
use super::super::error::IpcError;
use super::fields::{parse_u16, parse_u32, parse_u64, parse_usize};
use crate::layout::MAX_PANES;

/// Metadata row returned by the list operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaneInfo {
    /// Pane identifier.
    pub id: u32,
    /// Terminal columns.
    pub cols: u16,
    /// Terminal rows.
    pub rows: u16,
    /// Owning client identity.
    pub owner: u64,
    /// Whether the child process is still running.
    pub alive: bool,
    /// Bytes currently buffered.
    pub buffered: usize,
    /// Oldest retained output offset.
    pub base_offset: u64,
    /// Next output offset.
    pub end_offset: u64,
}

/// Encodes list rows as newline-separated ASCII records.
#[must_use]
pub fn encode_list(panes: &[PaneInfo]) -> Vec<u8> {
    let mut out = String::new();
    for pane in panes {
        out.push_str(&format!(
            "{} {} {} {} {} {} {} {}\n",
            pane.id,
            pane.cols,
            pane.rows,
            pane.owner,
            u8::from(pane.alive),
            pane.buffered,
            pane.base_offset,
            pane.end_offset
        ));
    }
    out.into_bytes()
}

/// Decodes list rows with count, field and size bounds.
pub fn decode_list(payload: &[u8]) -> Result<Vec<PaneInfo>, IpcError> {
    if payload.len() > MAX_RESPONSE_BYTES {
        return Err(IpcError::TooLarge {
            limit: MAX_RESPONSE_BYTES,
        });
    }
    let text = std::str::from_utf8(payload)
        .map_err(|_| IpcError::Protocol("list payload not UTF-8".into()))?;
    let mut panes = Vec::new();
    for line in text.lines() {
        if panes.len() >= MAX_PANES {
            return Err(IpcError::TooLarge { limit: MAX_PANES });
        }
        let fields: Vec<&str> = line.split_whitespace().collect();
        let [id, cols, rows, owner, alive, buffered, base, end] = fields.as_slice() else {
            return Err(IpcError::Protocol("malformed list row".into()));
        };
        let alive = match *alive {
            "0" => false,
            "1" => true,
            _ => return Err(IpcError::Protocol("invalid alive flag".into())),
        };
        panes.push(PaneInfo {
            id: parse_u32(id, "list id")?,
            cols: parse_u16(cols, "list cols")?,
            rows: parse_u16(rows, "list rows")?,
            owner: parse_u64(owner, "list owner")?,
            alive,
            buffered: parse_usize(buffered, "list buffered")?,
            base_offset: parse_u64(base, "list base")?,
            end_offset: parse_u64(end, "list end")?,
        });
    }
    Ok(panes)
}

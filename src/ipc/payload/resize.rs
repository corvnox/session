// SPDX-License-Identifier: GPL-3.0-or-later

//! Resize and close request payload codecs.

use super::super::error::IpcError;
use super::fields::{parse_u16, parse_u32};

/// Encodes a resize payload.
#[must_use]
pub fn encode_resize(pane: u32, cols: u16, rows: u16) -> Vec<u8> {
    format!("{pane} {cols} {rows}").into_bytes()
}

/// Decodes a resize payload requiring non-zero dimensions.
pub fn decode_resize(payload: &[u8]) -> Result<(u32, u16, u16), IpcError> {
    let text = std::str::from_utf8(payload)
        .map_err(|_| IpcError::Protocol("resize payload not UTF-8".into()))?;
    let fields: Vec<&str> = text.split_whitespace().collect();
    let [pane, cols, rows] = fields.as_slice() else {
        return Err(IpcError::Protocol("malformed resize payload".into()));
    };
    let pane = parse_u32(pane, "resize pane")?;
    let cols = parse_u16(cols, "resize cols")?;
    let rows = parse_u16(rows, "resize rows")?;
    if pane == 0 || cols == 0 || rows == 0 {
        return Err(IpcError::Protocol("invalid resize payload".into()));
    }
    Ok((pane, cols, rows))
}

/// Encodes a single-pane payload used by close.
#[must_use]
pub fn encode_pane(pane: u32) -> Vec<u8> {
    pane.to_string().into_bytes()
}

/// Decodes a single-pane payload.
pub fn decode_pane(payload: &[u8]) -> Result<u32, IpcError> {
    let text = std::str::from_utf8(payload)
        .map_err(|_| IpcError::Protocol("pane payload not UTF-8".into()))?;
    let fields: Vec<&str> = text.split_whitespace().collect();
    let [pane] = fields.as_slice() else {
        return Err(IpcError::Protocol("malformed pane payload".into()));
    };
    let pane = parse_u32(pane, "pane id")?;
    if pane == 0 {
        return Err(IpcError::Protocol("invalid pane id".into()));
    }
    Ok(pane)
}

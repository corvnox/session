// SPDX-License-Identifier: GPL-3.0-or-later

//! Input request payload codec (pane header line plus raw bytes).

use super::super::bounds::MAX_REQUEST_BYTES;
use super::super::error::IpcError;
use super::fields::parse_u32;

/// Encodes pane id header and raw input bytes.
#[must_use]
pub fn encode_input(pane: u32, bytes: &[u8]) -> Vec<u8> {
    let header = format!("{pane}\n");
    let mut payload = Vec::with_capacity(header.len() + bytes.len());
    payload.extend_from_slice(header.as_bytes());
    payload.extend_from_slice(bytes);
    payload
}

/// Decodes an input payload into `(pane, raw_bytes)`.
pub fn decode_input(payload: &[u8]) -> Result<(u32, &[u8]), IpcError> {
    if payload.len() > MAX_REQUEST_BYTES {
        return Err(IpcError::TooLarge {
            limit: MAX_REQUEST_BYTES,
        });
    }
    let newline = payload
        .iter()
        .take(32)
        .position(|&byte| byte == b'\n')
        .ok_or_else(|| IpcError::Protocol("missing input pane header".into()))?;
    let header = std::str::from_utf8(&payload[..newline])
        .map_err(|_| IpcError::Protocol("input header not UTF-8".into()))?;
    let pane = parse_u32(header, "input pane")?;
    if pane == 0 {
        return Err(IpcError::Protocol("invalid input pane".into()));
    }
    Ok((pane, &payload[newline + 1..]))
}

// SPDX-License-Identifier: GPL-3.0-or-later

//! Output snapshot/event chunk codec.

use super::super::bounds::MAX_RESPONSE_BYTES;
use super::super::error::IpcError;
use super::fields::parse_u64;

/// Bounded output slice with offset accounting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutputChunk {
    /// Offset of the first returned byte.
    pub offset: u64,
    /// Offset immediately after the last returned byte.
    pub next: u64,
    /// Bytes dropped before `offset` because the requested offset was too old.
    pub dropped: u64,
    /// Returned output bytes.
    pub bytes: Vec<u8>,
}

/// Encodes an output chunk as a numeric header line plus raw bytes.
#[must_use]
pub fn encode_output(chunk: &OutputChunk) -> Vec<u8> {
    let header = format!("{} {} {}\n", chunk.offset, chunk.next, chunk.dropped);
    let mut payload = Vec::with_capacity(header.len() + chunk.bytes.len());
    payload.extend_from_slice(header.as_bytes());
    payload.extend_from_slice(&chunk.bytes);
    payload
}

/// Decodes an output chunk validating offsets and payload bounds.
pub fn decode_output(payload: &[u8]) -> Result<OutputChunk, IpcError> {
    if payload.len() > MAX_RESPONSE_BYTES {
        return Err(IpcError::TooLarge {
            limit: MAX_RESPONSE_BYTES,
        });
    }
    let newline = payload
        .iter()
        .take(96)
        .position(|&byte| byte == b'\n')
        .ok_or_else(|| IpcError::Protocol("missing output header".into()))?;
    let header = std::str::from_utf8(&payload[..newline])
        .map_err(|_| IpcError::Protocol("output header not UTF-8".into()))?;
    let fields: Vec<&str> = header.split_whitespace().collect();
    let [offset, next, dropped] = fields.as_slice() else {
        return Err(IpcError::Protocol("malformed output header".into()));
    };
    let offset = parse_u64(offset, "output offset")?;
    let next = parse_u64(next, "output next")?;
    let dropped = parse_u64(dropped, "output dropped")?;
    let bytes = payload[newline + 1..].to_vec();
    let expected = offset
        .checked_add(bytes.len() as u64)
        .ok_or_else(|| IpcError::Protocol("output offset overflow".into()))?;
    if next != expected {
        return Err(IpcError::Protocol("inconsistent output offsets".into()));
    }
    Ok(OutputChunk {
        offset,
        next,
        dropped,
        bytes,
    })
}

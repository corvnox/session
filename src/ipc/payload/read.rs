// SPDX-License-Identifier: GPL-3.0-or-later

//! Read and attach request payload codecs.

use super::super::bounds::MAX_RESPONSE_BYTES;
use super::super::error::IpcError;
use super::fields::{parse_u32, parse_u64, parse_usize};

/// Read request parameters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadSpec {
    /// Pane identifier.
    pub pane: u32,
    /// Starting byte offset.
    pub offset: u64,
    /// Maximum bytes requested (bounded by response cap).
    pub max: usize,
}

/// Attach request parameters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttachSpec {
    /// Pane identifier.
    pub pane: u32,
    /// Starting byte offset.
    pub offset: u64,
    /// Maximum snapshot bytes requested.
    pub max: usize,
    /// Whether to follow output after the snapshot.
    pub follow: bool,
}

/// Encodes a read request payload.
pub fn encode_read(spec: &ReadSpec) -> Result<Vec<u8>, IpcError> {
    validate(spec.pane, spec.max)?;
    Ok(format!("{} {} {}", spec.pane, spec.offset, spec.max).into_bytes())
}

/// Decodes a read request payload.
pub fn decode_read(payload: &[u8]) -> Result<ReadSpec, IpcError> {
    let text = std::str::from_utf8(payload)
        .map_err(|_| IpcError::Protocol("read payload not UTF-8".into()))?;
    let fields: Vec<&str> = text.split_whitespace().collect();
    let [pane, offset, max] = fields.as_slice() else {
        return Err(IpcError::Protocol("malformed read payload".into()));
    };
    let pane = parse_u32(pane, "read pane")?;
    let offset = parse_u64(offset, "read offset")?;
    let max = parse_usize(max, "read max")?;
    validate(pane, max)?;
    Ok(ReadSpec { pane, offset, max })
}

/// Encodes an attach request payload.
pub fn encode_attach(spec: &AttachSpec) -> Result<Vec<u8>, IpcError> {
    validate(spec.pane, spec.max)?;
    let follow = u8::from(spec.follow);
    Ok(format!("{} {} {} {}", spec.pane, spec.offset, spec.max, follow).into_bytes())
}

/// Decodes an attach request payload.
pub fn decode_attach(payload: &[u8]) -> Result<AttachSpec, IpcError> {
    let text = std::str::from_utf8(payload)
        .map_err(|_| IpcError::Protocol("attach payload not UTF-8".into()))?;
    let fields: Vec<&str> = text.split_whitespace().collect();
    let [pane, offset, max, follow] = fields.as_slice() else {
        return Err(IpcError::Protocol("malformed attach payload".into()));
    };
    let pane = parse_u32(pane, "attach pane")?;
    let offset = parse_u64(offset, "attach offset")?;
    let max = parse_usize(max, "attach max")?;
    validate(pane, max)?;
    let follow = match *follow {
        "0" => false,
        "1" => true,
        _ => return Err(IpcError::Protocol("invalid follow flag".into())),
    };
    Ok(AttachSpec {
        pane,
        offset,
        max,
        follow,
    })
}

fn validate(pane: u32, max: usize) -> Result<(), IpcError> {
    if pane == 0 || max > MAX_RESPONSE_BYTES {
        return Err(IpcError::Protocol("invalid read/attach payload".into()));
    }
    Ok(())
}

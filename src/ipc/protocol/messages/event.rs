// SPDX-License-Identifier: GPL-3.0-or-later

//! Streamed event frame encoding and decoding.

use std::io::{Read, Write};

use super::super::super::bounds::MAX_EVENT_BYTES;
use super::super::super::error::IpcError;
use super::super::super::framing::ProtocolStream;
use super::fields::{parse_len, parse_u64};

/// Streamed output event sent while a client follows an attachment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventFrame {
    /// Pane identifier.
    pub pane: u32,
    /// Byte offset this chunk starts at.
    pub offset: u64,
    /// Raw output bytes.
    pub payload: Vec<u8>,
}

/// Writes an event frame bounded by `MAX_EVENT_BYTES`.
pub fn write_event<S: Read + Write>(
    io: &mut ProtocolStream<S>,
    event: &EventFrame,
) -> Result<(), IpcError> {
    let header = format!(
        "EVENT {} {} {}",
        event.pane,
        event.offset,
        event.payload.len()
    );
    io.write_frame(&header, &event.payload, MAX_EVENT_BYTES)
}

/// Reads an event frame.
pub fn read_event<S: Read + Write>(io: &mut ProtocolStream<S>) -> Result<EventFrame, IpcError> {
    let line = io.read_line()?;
    let fields: Vec<&str> = line.split_whitespace().collect();
    let ["EVENT", pane, offset, len] = fields.as_slice() else {
        return Err(IpcError::Protocol("malformed EVENT".into()));
    };
    let pane = pane
        .parse::<u32>()
        .map_err(|_| IpcError::Protocol("invalid event pane".into()))?;
    let offset = parse_u64(offset, "event offset")?;
    let len = parse_len(len)?;
    let payload = io.read_payload(len, MAX_EVENT_BYTES)?;
    Ok(EventFrame {
        pane,
        offset,
        payload,
    })
}

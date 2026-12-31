// SPDX-License-Identifier: GPL-3.0-or-later

//! Request frame encoding and decoding.

use std::io::{Read, Write};

use super::super::super::bounds::MAX_REQUEST_BYTES;
use super::super::super::error::IpcError;
use super::super::super::framing::ProtocolStream;
use super::super::super::operation::Operation;
use super::fields::{parse_len, parse_u64};

/// Client request frame with operation and opaque payload.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestFrame {
    /// Request identifier echoed in the response.
    pub id: u64,
    /// Requested operation.
    pub operation: Operation,
    /// Operation-specific payload bytes.
    pub payload: Vec<u8>,
}

/// Writes a request frame bounded by `MAX_REQUEST_BYTES`.
pub fn write_request<S: Read + Write>(
    io: &mut ProtocolStream<S>,
    request: &RequestFrame,
) -> Result<(), IpcError> {
    let header = format!(
        "REQ {} {} {}",
        request.id,
        request.operation.as_str(),
        request.payload.len()
    );
    io.write_frame(&header, &request.payload, MAX_REQUEST_BYTES)
}

/// Reads a request frame rejecting unknown operations and oversized payloads.
pub fn read_request<S: Read + Write>(io: &mut ProtocolStream<S>) -> Result<RequestFrame, IpcError> {
    let line = io.read_line()?;
    let fields: Vec<&str> = line.split_whitespace().collect();
    let ["REQ", id, operation, len] = fields.as_slice() else {
        return Err(IpcError::Protocol("malformed REQ".into()));
    };
    let id = parse_u64(id, "request id")?;
    let operation = Operation::parse(operation)
        .ok_or_else(|| IpcError::Protocol("unknown operation".into()))?;
    let len = parse_len(len)?;
    let payload = io.read_payload(len, MAX_REQUEST_BYTES)?;
    Ok(RequestFrame {
        id,
        operation,
        payload,
    })
}

// SPDX-License-Identifier: GPL-3.0-or-later

//! Response frame encoding and decoding.

use std::io::{Read, Write};

use super::super::super::bounds::MAX_RESPONSE_BYTES;
use super::super::super::error::IpcError;
use super::super::super::error_code::ErrorCode;
use super::super::super::framing::ProtocolStream;
use super::fields::{MAX_ERROR_MESSAGE_BYTES, error_text, parse_len, parse_u64};

/// Server response frame correlated by request id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResponseFrame {
    /// Successful response with payload.
    Ok {
        /// Echoed request identifier.
        id: u64,
        /// Response payload.
        payload: Vec<u8>,
    },
    /// Error response with stable code and short message.
    Err {
        /// Echoed request identifier.
        id: u64,
        /// Stable error code.
        code: ErrorCode,
        /// Short message (no secrets).
        message: String,
    },
}

/// Writes a response frame bounded by `MAX_RESPONSE_BYTES`.
pub fn write_response<S: Read + Write>(
    io: &mut ProtocolStream<S>,
    response: &ResponseFrame,
) -> Result<(), IpcError> {
    match response {
        ResponseFrame::Ok { id, payload } => {
            let header = format!("RESP {} OK {}", id, payload.len());
            io.write_frame(&header, payload, MAX_RESPONSE_BYTES)
        }
        ResponseFrame::Err { id, code, message } => {
            let text = error_text(message);
            let header = format!("RESP {} ERR {} {}", id, code.as_str(), text.len());
            io.write_frame(&header, text.as_bytes(), MAX_ERROR_MESSAGE_BYTES)
        }
    }
}

/// Reads a response frame.
pub fn read_response<S: Read + Write>(
    io: &mut ProtocolStream<S>,
) -> Result<ResponseFrame, IpcError> {
    let line = io.read_line()?;
    let fields: Vec<&str> = line.split_whitespace().collect();
    match fields.as_slice() {
        ["RESP", id, "OK", len] => {
            let id = parse_u64(id, "response id")?;
            let len = parse_len(len)?;
            let payload = io.read_payload(len, MAX_RESPONSE_BYTES)?;
            Ok(ResponseFrame::Ok { id, payload })
        }
        ["RESP", id, "ERR", code, len] => {
            let id = parse_u64(id, "response id")?;
            let code = ErrorCode::parse(code)
                .ok_or_else(|| IpcError::Protocol("unknown error code".into()))?;
            let len = parse_len(len)?;
            let payload = io.read_payload(len, MAX_ERROR_MESSAGE_BYTES)?;
            let message = String::from_utf8(payload)
                .map_err(|_| IpcError::Protocol("error message not UTF-8".into()))?;
            Ok(ResponseFrame::Err { id, code, message })
        }
        _ => Err(IpcError::Protocol("malformed RESP".into())),
    }
}

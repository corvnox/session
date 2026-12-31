// SPDX-License-Identifier: GPL-3.0-or-later

//! DENY handshake frame.

use std::io::{Read, Write};

use super::super::super::error::IpcError;
use super::super::super::error_code::ErrorCode;
use super::super::super::framing::ProtocolStream;

/// Writes a DENY line.
pub fn write_deny<S: Read + Write>(
    io: &mut ProtocolStream<S>,
    code: ErrorCode,
) -> Result<(), IpcError> {
    io.write_frame(&format!("DENY {}", code.as_str()), &[], 0)
}

/// Reads a DENY line into an `IpcError::Denied`.
pub fn read_deny<S: Read + Write>(io: &mut ProtocolStream<S>) -> Result<IpcError, IpcError> {
    let line = io.read_line()?;
    let fields: Vec<&str> = line.split_whitespace().collect();
    let ["DENY", code] = fields.as_slice() else {
        return Err(IpcError::Protocol("malformed DENY".into()));
    };
    let code =
        ErrorCode::parse(code).ok_or_else(|| IpcError::Protocol("invalid DENY code".into()))?;
    Ok(IpcError::Denied {
        code,
        message: "peer denied handshake".into(),
    })
}

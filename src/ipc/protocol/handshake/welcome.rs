// SPDX-License-Identifier: GPL-3.0-or-later

//! Server WELCOME frame with explicit granted capability.

use std::io::{Read, Write};

use super::super::super::bounds::PROTOCOL_VERSION;
use super::super::super::capability::Capability;
use super::super::super::error::IpcError;
use super::super::super::error_code::ErrorCode;
use super::super::super::framing::ProtocolStream;
use super::token::parse_u32;

/// Server welcome with the explicitly granted capability.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Welcome {
    /// Negotiated protocol version.
    pub version: u32,
    /// Granted capability (clamped to the token ceiling).
    pub capability: Capability,
}

/// Writes the server WELCOME line with the granted capability.
pub fn write_welcome<S: Read + Write>(
    io: &mut ProtocolStream<S>,
    welcome: &Welcome,
) -> Result<(), IpcError> {
    let line = format!(
        "WELCOME {} {}",
        welcome.version,
        welcome.capability.as_str()
    );
    io.write_frame(&line, &[], 0)
}

/// Reads a WELCOME line.
pub fn read_welcome<S: Read + Write>(io: &mut ProtocolStream<S>) -> Result<Welcome, IpcError> {
    let line = io.read_line()?;
    let fields: Vec<&str> = line.split_whitespace().collect();
    let ["WELCOME", version, capability] = fields.as_slice() else {
        return Err(IpcError::Protocol("malformed WELCOME".into()));
    };
    let version = parse_u32(version, "welcome version")?;
    if version != PROTOCOL_VERSION {
        return Err(IpcError::Protocol("welcome version mismatch".into()));
    }
    let capability = Capability::parse(capability)
        .ok_or_else(|| IpcError::Protocol("invalid welcome capability".into()))?;
    Ok(Welcome {
        version,
        capability,
    })
}

/// Reads either WELCOME or DENY and returns the negotiated welcome.
pub fn read_handshake<S: Read + Write>(io: &mut ProtocolStream<S>) -> Result<Welcome, IpcError> {
    let line = io.read_line()?;
    let fields: Vec<&str> = line.split_whitespace().collect();
    match fields.as_slice() {
        ["WELCOME", version, capability] => {
            let version = parse_u32(version, "welcome version")?;
            if version != PROTOCOL_VERSION {
                return Err(IpcError::Protocol("welcome version mismatch".into()));
            }
            let capability = Capability::parse(capability)
                .ok_or_else(|| IpcError::Protocol("invalid welcome capability".into()))?;
            Ok(Welcome {
                version,
                capability,
            })
        }
        ["DENY", code] => {
            let code = ErrorCode::parse(code)
                .ok_or_else(|| IpcError::Protocol("invalid DENY code".into()))?;
            Err(IpcError::Denied {
                code,
                message: "peer denied handshake".into(),
            })
        }
        _ => Err(IpcError::Protocol("malformed handshake response".into())),
    }
}

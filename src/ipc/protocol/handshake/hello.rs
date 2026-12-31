// SPDX-License-Identifier: GPL-3.0-or-later

//! Client HELLO frame carrying requested capability and token.

use std::io::{Read, Write};

use super::super::super::capability::Capability;
use super::super::super::error::IpcError;
use super::super::super::framing::ProtocolStream;
use super::token::{parse_u32, validate_token};

/// Client hello with requested capability and secret token.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hello {
    /// Client protocol version.
    pub version: u32,
    /// Requested capability ceiling.
    pub capability: Capability,
    /// Auth token (never logged).
    pub token: String,
}

/// Writes the client HELLO line.
pub fn write_hello<S: Read + Write>(
    io: &mut ProtocolStream<S>,
    hello: &Hello,
) -> Result<(), IpcError> {
    validate_token(&hello.token)?;
    let line = format!(
        "HELLO {} {} {}",
        hello.version,
        hello.capability.as_str(),
        hello.token
    );
    io.write_frame(&line, &[], 0)
}

/// Reads and validates a client HELLO line.
pub fn read_hello<S: Read + Write>(io: &mut ProtocolStream<S>) -> Result<Hello, IpcError> {
    let line = io.read_line()?;
    let fields: Vec<&str> = line.split_whitespace().collect();
    let ["HELLO", version, capability, token] = fields.as_slice() else {
        return Err(IpcError::Protocol("malformed HELLO".into()));
    };
    let version = parse_u32(version, "hello version")?;
    let capability = Capability::parse(capability)
        .ok_or_else(|| IpcError::Protocol("invalid capability".into()))?;
    validate_token(token)?;
    Ok(Hello {
        version,
        capability,
        token: (*token).to_owned(),
    })
}

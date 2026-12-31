// SPDX-License-Identifier: GPL-3.0-or-later

//! Handshake authentication with explicit capability grant and auditing.

use std::io::{Read, Write};

use super::super::context::ConnectionContext;
use crate::ipc::bounds::PROTOCOL_VERSION;
use crate::ipc::error::IpcError;
use crate::ipc::error_code::ErrorCode;
use crate::ipc::framing::ProtocolStream;
use crate::ipc::protocol::{Welcome, read_hello, write_deny, write_welcome};

pub(super) fn authenticate<S: Read + Write>(
    io: &mut ProtocolStream<S>,
    context: &ConnectionContext,
) -> Result<crate::ipc::ClientIdentity, IpcError> {
    let hello = match read_hello(io) {
        Ok(hello) => hello,
        Err(error) => {
            let _ = write_deny(io, ErrorCode::BadRequest);
            return Err(error);
        }
    };
    if hello.version != PROTOCOL_VERSION {
        context
            .audit
            .record(format!("deny handshake version={}", hello.version));
        let _ = write_deny(io, ErrorCode::Version);
        return Err(IpcError::Denied {
            code: ErrorCode::Version,
            message: "unsupported protocol version".into(),
        });
    }
    let Some(identity) = context.tokens.authenticate(&hello.token, hello.capability) else {
        context
            .audit
            .record(format!("deny auth requested={}", hello.capability.as_str()));
        let _ = write_deny(io, ErrorCode::Unauthorized);
        return Err(IpcError::Denied {
            code: ErrorCode::Unauthorized,
            message: "authentication failed".into(),
        });
    };
    let welcome = Welcome {
        version: PROTOCOL_VERSION,
        capability: identity.capability,
    };
    write_welcome(io, &welcome)?;
    Ok(identity)
}

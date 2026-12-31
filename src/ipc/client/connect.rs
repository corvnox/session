// SPDX-License-Identifier: GPL-3.0-or-later

//! Client connection setup, handshake and request/response exchange.

use std::path::Path;
use std::time::Duration;

use crate::ipc::bounds::{CONNECTION_TIMEOUT, PROTOCOL_VERSION};
use crate::ipc::capability::Capability;
use crate::ipc::error::IpcError;
use crate::ipc::framing::ProtocolStream;
use crate::ipc::operation::Operation;
use crate::ipc::protocol::{
    Hello, RequestFrame, ResponseFrame, read_handshake, read_response, write_hello, write_request,
};

/// Connected and authenticated local IPC client.
pub struct IpcClient {
    pub(super) stream: ProtocolStream<std::os::unix::net::UnixStream>,
    pub(super) capability: Capability,
    pub(super) next_id: u64,
}

impl IpcClient {
    /// Connects to `path`, performs HELLO/WELCOME and records granted capability.
    pub fn connect(path: &Path, token: &str, requested: Capability) -> Result<Self, IpcError> {
        let stream = std::os::unix::net::UnixStream::connect(path)?;
        stream.set_read_timeout(Some(CONNECTION_TIMEOUT))?;
        stream.set_write_timeout(Some(CONNECTION_TIMEOUT))?;
        let mut protocol = ProtocolStream::new(stream);
        let hello = Hello {
            version: PROTOCOL_VERSION,
            capability: requested,
            token: token.to_owned(),
        };
        write_hello(&mut protocol, &hello)?;
        let welcome = read_handshake(&mut protocol)?;
        Ok(Self {
            stream: protocol,
            capability: welcome.capability,
            next_id: 1,
        })
    }

    /// Returns the capability granted explicitly by the server.
    #[must_use]
    pub fn granted_capability(&self) -> Capability {
        self.capability
    }

    /// Adjusts the socket read timeout (e.g. for non-following commands).
    pub fn set_read_timeout(&self, timeout: Option<Duration>) -> Result<(), IpcError> {
        self.stream
            .get_ref()
            .set_read_timeout(timeout)
            .map_err(IpcError::Io)
    }

    /// Sends one operation request and awaits its correlated response.
    pub fn request(&mut self, operation: Operation, payload: &[u8]) -> Result<Vec<u8>, IpcError> {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1).max(1);
        let frame = RequestFrame {
            id,
            operation,
            payload: payload.to_vec(),
        };
        write_request(&mut self.stream, &frame)?;
        match read_response(&mut self.stream)? {
            ResponseFrame::Ok {
                id: response_id,
                payload,
            } if response_id == id => Ok(payload),
            ResponseFrame::Ok { .. } => Err(IpcError::Protocol("response id mismatch".into())),
            ResponseFrame::Err {
                id: response_id,
                code,
                message,
            } if response_id == id => Err(IpcError::Denied { code, message }),
            ResponseFrame::Err { .. } => {
                Err(IpcError::Protocol("error response id mismatch".into()))
            }
        }
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later

//! High-level typed operations on the IPC client.

use crate::ipc::error::IpcError;
use crate::ipc::operation::Operation;
use crate::ipc::payload::{
    AttachSpec, NewSpec, OutputChunk, PaneInfo, ReadSpec, decode_list, decode_output,
    encode_attach, encode_input, encode_new, encode_pane, encode_read, encode_resize,
};
use crate::ipc::protocol::{EventFrame, read_event};

use super::connect::IpcClient;

impl IpcClient {
    /// Lists panes visible to this session.
    pub fn list(&mut self) -> Result<Vec<PaneInfo>, IpcError> {
        let payload = self.request(Operation::List, &[])?;
        decode_list(&payload)
    }

    /// Creates a new pane and returns its id.
    pub fn new_pane(&mut self, spec: &NewSpec) -> Result<u32, IpcError> {
        let payload = encode_new(spec)?;
        let response = self.request(Operation::New, &payload)?;
        let text = std::str::from_utf8(&response)
            .map_err(|_| IpcError::Protocol("new response not UTF-8".into()))?;
        text.trim()
            .parse::<u32>()
            .map_err(|_| IpcError::Protocol("invalid new pane id".into()))
    }

    /// Sends raw input bytes to a pane.
    pub fn send_input(&mut self, pane: u32, bytes: &[u8]) -> Result<(), IpcError> {
        let payload = encode_input(pane, bytes);
        self.request(Operation::Input, &payload).map(|_| ())
    }

    /// Resizes a pane.
    pub fn resize(&mut self, pane: u32, cols: u16, rows: u16) -> Result<(), IpcError> {
        let payload = encode_resize(pane, cols, rows);
        self.request(Operation::Resize, &payload).map(|_| ())
    }

    /// Closes a pane.
    pub fn close(&mut self, pane: u32) -> Result<(), IpcError> {
        let payload = encode_pane(pane);
        self.request(Operation::Close, &payload).map(|_| ())
    }

    /// Reads a bounded output snapshot from `offset`.
    pub fn read_output(
        &mut self,
        pane: u32,
        offset: u64,
        max: usize,
    ) -> Result<OutputChunk, IpcError> {
        let payload = encode_read(&ReadSpec { pane, offset, max })?;
        let response = self.request(Operation::Read, &payload)?;
        decode_output(&response)
    }

    /// Attaches to a pane, returning the bounded snapshot and optional follow.
    pub fn attach(
        &mut self,
        pane: u32,
        offset: u64,
        max: usize,
        follow: bool,
    ) -> Result<OutputChunk, IpcError> {
        let spec = AttachSpec {
            pane,
            offset,
            max,
            follow,
        };
        let payload = encode_attach(&spec)?;
        let response = self.request(Operation::Attach, &payload)?;
        decode_output(&response)
    }

    /// Requests graceful daemon shutdown (requires control capability).
    pub fn shutdown(&mut self) -> Result<(), IpcError> {
        self.request(Operation::Shutdown, &[]).map(|_| ())
    }

    /// Reads the next streamed event on a following attachment.
    pub fn read_event(&mut self) -> Result<EventFrame, IpcError> {
        read_event(&mut self.stream)
    }
}

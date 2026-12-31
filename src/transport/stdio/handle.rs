// SPDX-License-Identifier: GPL-3.0-or-later

//! PtyHandle read/write/resize and Transport marker for stdio transport.

use corvnox_platform::{PtyError, PtyHandle, PtySize, ReadOutcome, WriteOutcome};

use super::super::bounds::MAX_STDIO_WRITE_BYTES;
use super::super::trait_def::{Transport, TransportKind};
use super::command::SshStdio;
use super::shared::lock;

impl PtyHandle for SshStdio {
    fn read(&mut self, buf: &mut [u8]) -> Result<ReadOutcome, PtyError> {
        if buf.is_empty() {
            return Ok(ReadOutcome::Data(0));
        }
        let mut guard = lock(&self.shared.buffers);
        if guard.output.is_empty() {
            return Ok(if guard.output_eof {
                ReadOutcome::Eof
            } else {
                ReadOutcome::WouldBlock
            });
        }
        let count = guard.output.len().min(buf.len());
        for slot in &mut buf[..count] {
            if let Some(byte) = guard.output.pop_front() {
                *slot = byte;
            }
        }
        drop(guard);
        self.shared.ready.notify_all();
        Ok(ReadOutcome::Data(count))
    }

    fn write(&mut self, bytes: &[u8]) -> Result<WriteOutcome, PtyError> {
        if bytes.is_empty() {
            return Ok(WriteOutcome::Written(0));
        }
        let mut guard = lock(&self.shared.buffers);
        if guard.input_closed {
            return Err(PtyError::Closed);
        }
        if guard.input.len().saturating_add(bytes.len()) > MAX_STDIO_WRITE_BYTES {
            return Ok(WriteOutcome::WouldBlock);
        }
        guard.input.extend(bytes.iter().copied());
        drop(guard);
        self.shared.ready.notify_all();
        Ok(WriteOutcome::Written(bytes.len()))
    }

    fn resize(&mut self, size: PtySize) -> Result<(), PtyError> {
        *lock(&self.shared.size) = size;
        Ok(())
    }

    fn try_wait(&mut self) -> Result<Option<corvnox_platform::ExitInfo>, PtyError> {
        super::handle_lifecycle::try_wait(self)
    }

    fn wait(&mut self) -> Result<corvnox_platform::ExitInfo, PtyError> {
        super::handle_lifecycle::wait(self)
    }

    fn kill(&mut self) -> Result<(), PtyError> {
        super::handle_lifecycle::kill(self)
    }
}

impl Transport for SshStdio {
    fn kind(&self) -> TransportKind {
        TransportKind::SshStdio
    }
}

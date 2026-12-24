// SPDX-License-Identifier: GPL-3.0-or-later

//! Direct-mode PTY pumping: output draining, reply input, flush and resize.

use std::io;

use corvnox_platform::{ExitInfo, PtyError, PtySize, ReadOutcome, WriteOutcome};

use crate::error::SessionError;
use crate::pane::{Pane, PumpReport};

const READ_CHUNK_BYTES: usize = 8 * 1024;
const MAX_OUTPUT_BYTES_PER_PUMP: usize = 256 * 1024;

impl Pane {
    /// Performs one bounded direct-mode pass.
    ///
    /// Reads available PTY output into the kernel, syncs input modes, queues
    /// kernel protocol replies, flushes pending input, and polls the child.
    pub fn pump(&mut self) -> Result<PumpReport, SessionError> {
        let mut report = PumpReport::default();
        let mut buffer = [0_u8; READ_CHUNK_BYTES];
        while report.output_bytes < MAX_OUTPUT_BYTES_PER_PUMP {
            let remaining = MAX_OUTPUT_BYTES_PER_PUMP - report.output_bytes;
            let limit = remaining.min(buffer.len());
            match self.handle.read(&mut buffer[..limit])? {
                ReadOutcome::Data(0) | ReadOutcome::Eof => {
                    self.eof = true;
                    break;
                }
                ReadOutcome::WouldBlock => break,
                ReadOutcome::Data(count) => {
                    report.output_bytes += count;
                    self.terminal.feed(&buffer[..count]);
                }
            }
        }
        report.output_budget_exhausted = report.output_bytes == MAX_OUTPUT_BYTES_PER_PUMP;
        self.sync_modes();

        let replies = self.terminal.take_replies();
        let reply_bytes = replies.iter().map(Vec::len).sum::<usize>();
        if reply_bytes > 0 {
            self.ensure_pending_capacity(reply_bytes)?;
            for reply in replies {
                if !reply.is_empty() {
                    report.replies_queued += 1;
                    self.pending_input.extend(reply);
                }
            }
        }

        report.input_bytes_written = self.flush_input()?;
        if self.exit.is_none() {
            self.exit = self.handle.try_wait()?;
        }
        report.eof = self.eof;
        report.exit = self.exit;
        Ok(report)
    }

    /// Writes queued input to the PTY until blocked or empty.
    pub fn flush_input(&mut self) -> Result<usize, SessionError> {
        let mut flushed = 0;
        loop {
            let (front, back) = self.pending_input.as_slices();
            let chunk = if front.is_empty() { back } else { front };
            if chunk.is_empty() {
                break;
            }
            let chunk_len = chunk.len();
            match self.handle.write(chunk)? {
                WriteOutcome::WouldBlock => break,
                WriteOutcome::Written(0) => {
                    return Err(PtyError::Closed.into());
                }
                WriteOutcome::Written(count) => {
                    if count > chunk_len {
                        let error = io::Error::new(
                            io::ErrorKind::InvalidData,
                            "PTY backend reported more bytes than written",
                        );
                        return Err(PtyError::io("write PTY", error).into());
                    }
                    self.pending_input.drain(..count);
                    flushed += count;
                }
            }
        }
        Ok(flushed)
    }

    /// Resizes the PTY and kernel screen, then records the new size.
    pub fn resize(&mut self, cols: u16, rows: u16) -> Result<(), SessionError> {
        let size = PtySize::new(rows.max(1), cols.max(1));
        self.handle.resize(size)?;
        self.terminal
            .resize(usize::from(size.cols), usize::from(size.rows));
        self.size = size;
        Ok(())
    }

    /// Waits for the child to exit and caches its exit information.
    pub fn wait(&mut self) -> Result<ExitInfo, SessionError> {
        if let Some(exit) = self.exit {
            return Ok(exit);
        }
        let exit = self.handle.wait()?;
        self.exit = Some(exit);
        Ok(exit)
    }
}

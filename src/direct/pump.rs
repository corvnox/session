// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_platform::ReadOutcome;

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
        self.pump_inner(|_| {})
    }

    /// Performs one bounded pass and appends raw PTY output bytes to `raw`.
    ///
    /// `raw` is cleared first; at most the per-pump output budget is appended.
    pub fn pump_with_output(&mut self, raw: &mut Vec<u8>) -> Result<PumpReport, SessionError> {
        raw.clear();
        self.pump_inner(|chunk| raw.extend_from_slice(chunk))
    }

    fn pump_inner(&mut self, mut on_output: impl FnMut(&[u8])) -> Result<PumpReport, SessionError> {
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
                    on_output(&buffer[..count]);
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
}

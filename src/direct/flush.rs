// SPDX-License-Identifier: GPL-3.0-or-later

use std::io;

use corvnox_platform::{PtyError, WriteOutcome};

use crate::error::SessionError;
use crate::pane::Pane;

impl Pane {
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
}

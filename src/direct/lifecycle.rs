// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_platform::{ExitInfo, PtySize};

use crate::error::SessionError;
use crate::pane::Pane;

impl Pane {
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

impl Pane {
    /// Requests termination of the child process through its PTY handle.
    pub fn kill(&mut self) -> Result<(), SessionError> {
        self.handle.kill()?;
        Ok(())
    }
}

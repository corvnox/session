// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_kernel::{CoreEvent, Screen, Terminal};
use corvnox_platform::{ExitInfo, PtySize};

use super::state::Pane;

impl Pane {
    /// Returns the current kernel screen.
    #[must_use]
    pub fn screen(&self) -> &Screen {
        self.terminal.screen()
    }

    /// Returns the underlying terminal kernel.
    #[must_use]
    pub fn terminal(&self) -> &Terminal {
        &self.terminal
    }

    /// Drains queued kernel events.
    pub fn take_events(&mut self) -> Vec<CoreEvent> {
        self.terminal.take_events()
    }

    /// Returns the current pane size.
    #[must_use]
    pub fn size(&self) -> PtySize {
        self.size
    }

    /// Returns whether the PTY reached EOF.
    #[must_use]
    pub fn is_eof(&self) -> bool {
        self.eof
    }

    /// Returns child exit information once observed.
    #[must_use]
    pub fn exit_info(&self) -> Option<ExitInfo> {
        self.exit
    }

    /// Returns the number of input bytes waiting for the PTY.
    #[must_use]
    pub fn pending_input_len(&self) -> usize {
        self.pending_input.len()
    }
}

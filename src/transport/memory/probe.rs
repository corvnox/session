// SPDX-License-Identifier: GPL-3.0-or-later

//! Inspection and scripted-output methods for the in-memory transport.

use corvnox_platform::{ExitInfo, PtySize};

use super::state::{MemoryTransport, lock};

impl MemoryTransport {
    /// Queues one output chunk for subsequent reads.
    pub fn push_output(&self, bytes: impl Into<Vec<u8>>) {
        lock(&self.state).output.push_back(bytes.into());
    }

    /// Sets the exit reported by `try_wait` and `wait`.
    pub fn finish(&self, exit: ExitInfo) {
        lock(&self.state).exit = Some(exit);
    }

    /// Returns captured input bytes.
    #[must_use]
    pub fn written(&self) -> Vec<u8> {
        lock(&self.state).written.clone()
    }

    /// Returns resize requests in order.
    #[must_use]
    pub fn resizes(&self) -> Vec<PtySize> {
        lock(&self.state).resizes.clone()
    }

    /// Returns whether `kill` was requested.
    #[must_use]
    pub fn is_killed(&self) -> bool {
        lock(&self.state).killed
    }
}

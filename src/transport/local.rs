// SPDX-License-Identifier: GPL-3.0-or-later

//! Local PTY transport reusing the platform PTY backend.

use corvnox_platform::{
    ExitInfo, PtyBackend, PtyError, PtyHandle, PtySize, ReadOutcome, SpawnSpec, WriteOutcome,
};

use super::trait_def::{Transport, TransportKind};

/// PTY transport wrapping a platform handle without extra buffering.
pub struct LocalPty {
    inner: Box<dyn PtyHandle>,
}

impl LocalPty {
    /// Spawns a local child through `backend` using `spec`.
    pub fn spawn(backend: &dyn PtyBackend, spec: &SpawnSpec) -> Result<Self, PtyError> {
        let inner = backend.spawn(spec)?;
        Ok(Self { inner })
    }

    /// Wraps an existing platform handle.
    #[must_use]
    pub fn from_handle(inner: Box<dyn PtyHandle>) -> Self {
        Self { inner }
    }

    /// Returns the wrapped platform handle.
    #[must_use]
    pub fn into_handle(self) -> Box<dyn PtyHandle> {
        self.inner
    }
}

impl PtyHandle for LocalPty {
    fn read(&mut self, buf: &mut [u8]) -> Result<ReadOutcome, PtyError> {
        self.inner.read(buf)
    }

    fn write(&mut self, bytes: &[u8]) -> Result<WriteOutcome, PtyError> {
        self.inner.write(bytes)
    }

    fn resize(&mut self, size: PtySize) -> Result<(), PtyError> {
        self.inner.resize(size)
    }

    fn try_wait(&mut self) -> Result<Option<ExitInfo>, PtyError> {
        self.inner.try_wait()
    }

    fn wait(&mut self) -> Result<ExitInfo, PtyError> {
        self.inner.wait()
    }

    fn kill(&mut self) -> Result<(), PtyError> {
        self.inner.kill()
    }
}

impl Transport for LocalPty {
    fn kind(&self) -> TransportKind {
        TransportKind::LocalPty
    }
}

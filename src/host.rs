// SPDX-License-Identifier: GPL-3.0-or-later

//! Direct-mode session host owning one pane for the first runtime slice.

use corvnox_platform::{PtyBackend, SpawnSpec};

use crate::error::SessionError;
use crate::pane::Pane;

/// Direct-mode host that spawns and owns one PTY pane.
pub struct SessionHost {
    pane: Pane,
}

impl SessionHost {
    /// Spawns a child through `backend` and wires it into a direct pane.
    pub fn spawn(backend: &dyn PtyBackend, spec: SpawnSpec) -> Result<Self, SessionError> {
        let size = spec.size;
        let handle = backend.spawn(&spec)?;
        Ok(Self {
            pane: Pane::new(handle, size),
        })
    }

    /// Creates a direct-mode session host (alias for [`Self::spawn`]).
    pub fn direct(backend: &dyn PtyBackend, spec: SpawnSpec) -> Result<Self, SessionError> {
        Self::spawn(backend, spec)
    }

    /// Borrows the owned pane.
    #[must_use]
    pub fn pane(&self) -> &Pane {
        &self.pane
    }

    /// Mutably borrows the owned pane.
    pub fn pane_mut(&mut self) -> &mut Pane {
        &mut self.pane
    }

    /// Consumes the host and returns its pane.
    #[must_use]
    pub fn into_pane(self) -> Pane {
        self.pane
    }
}

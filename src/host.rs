// SPDX-License-Identifier: GPL-3.0-or-later

//! Direct-mode session host owning one pane for the first runtime slice.

use corvnox_kernel::{TerminalColors, TerminalConfig};
use corvnox_platform::{PtyBackend, SpawnSpec};

use crate::error::SessionError;
use crate::pane::Pane;

/// Direct-mode host that spawns and owns one PTY pane.
pub struct SessionHost {
    pane: Pane,
}

impl SessionHost {
    /// Spawns a child through `backend` and wires it into a direct pane with
    /// the default terminal configuration derived from `spec.size`.
    pub fn spawn(backend: &dyn PtyBackend, spec: SpawnSpec) -> Result<Self, SessionError> {
        let cols = usize::from(spec.size.cols.max(1));
        let rows = usize::from(spec.size.rows.max(1));
        Self::spawn_with_config(backend, spec, TerminalConfig::new(cols, rows))
    }

    /// Spawns a child with personalised terminal colours.
    pub fn spawn_with_colors(
        backend: &dyn PtyBackend,
        spec: SpawnSpec,
        colors: TerminalColors,
    ) -> Result<Self, SessionError> {
        let cols = usize::from(spec.size.cols.max(1));
        let rows = usize::from(spec.size.rows.max(1));
        Self::spawn_with_config_and_colors(backend, spec, TerminalConfig::new(cols, rows), colors)
    }

    /// Spawns a child through `backend` and wires it into a direct pane with
    /// an explicit terminal configuration.
    ///
    /// `config.scrollback_lines`, `config.parser_limits` and `config.policy`
    /// are applied to the pane. `config.cols` and `config.rows` are ignored:
    /// the kernel screen always uses `spec.size` (each dimension clamped to at
    /// least 1) so the PTY grid and kernel screen agree.
    pub fn spawn_with_config(
        backend: &dyn PtyBackend,
        spec: SpawnSpec,
        config: TerminalConfig,
    ) -> Result<Self, SessionError> {
        Self::spawn_with_config_and_colors(backend, spec, config, TerminalColors::default())
    }

    /// Spawns a child with an explicit terminal configuration and initial
    /// colours.
    pub fn spawn_with_config_and_colors(
        backend: &dyn PtyBackend,
        spec: SpawnSpec,
        config: TerminalConfig,
        colors: TerminalColors,
    ) -> Result<Self, SessionError> {
        let size = spec.size;
        let handle = backend.spawn(&spec)?;
        Ok(Self {
            pane: Pane::new_with_config_and_colors(handle, size, config, colors),
        })
    }

    /// Creates a direct-mode session host (alias for [`Self::spawn`]).
    pub fn direct(backend: &dyn PtyBackend, spec: SpawnSpec) -> Result<Self, SessionError> {
        Self::spawn(backend, spec)
    }

    /// Creates a direct-mode session host with an explicit terminal
    /// configuration (alias for [`Self::spawn_with_config`]).
    pub fn direct_with_config(
        backend: &dyn PtyBackend,
        spec: SpawnSpec,
        config: TerminalConfig,
    ) -> Result<Self, SessionError> {
        Self::spawn_with_config(backend, spec, config)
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

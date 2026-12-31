// SPDX-License-Identifier: GPL-3.0-or-later

//! Daemon configuration with bounded defaults.

use std::time::Duration;

use super::super::bounds::{DEFAULT_OUTPUT_LIMIT, DEFAULT_POLL_INTERVAL, MAX_CLIENTS};
use super::super::error::DaemonError;
use crate::persist::SessionPaths;

/// Runtime settings for a spawned daemon.
#[derive(Clone, Debug)]
pub struct DaemonConfig {
    pub(super) paths: SessionPaths,
    pub(super) poll_interval: Duration,
    pub(super) output_limit: usize,
    pub(super) max_clients: usize,
}

impl DaemonConfig {
    /// Creates a config using default limits for `paths`.
    #[must_use]
    pub fn new(paths: SessionPaths) -> Self {
        Self {
            paths,
            poll_interval: DEFAULT_POLL_INTERVAL,
            output_limit: DEFAULT_OUTPUT_LIMIT,
            max_clients: MAX_CLIENTS,
        }
    }

    /// Resolves XDG state paths from the environment.
    pub fn from_env() -> Result<Self, DaemonError> {
        Ok(Self::new(SessionPaths::from_env()?))
    }

    /// Sets the pump/poll interval.
    #[must_use]
    pub fn with_poll_interval(mut self, interval: Duration) -> Self {
        self.poll_interval = interval.max(Duration::from_millis(1));
        self
    }

    /// Sets the per-pane output ring capacity in bytes.
    #[must_use]
    pub fn with_output_limit(mut self, limit: usize) -> Self {
        self.output_limit = limit.max(1);
        self
    }

    /// Sets the maximum concurrent client connections.
    #[must_use]
    pub fn with_max_clients(mut self, limit: usize) -> Self {
        self.max_clients = limit.max(1);
        self
    }

    /// Returns the resolved session paths.
    #[must_use]
    pub fn paths(&self) -> &SessionPaths {
        &self.paths
    }
}

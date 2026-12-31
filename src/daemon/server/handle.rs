// SPDX-License-Identifier: GPL-3.0-or-later

//! Running daemon handle with graceful shutdown and persistence.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use super::super::context::lock_state;
use super::super::error::DaemonError;
use super::super::state::SessionState;
use crate::ipc::AuditLog;
use crate::persist::SessionPaths;

/// Handle to a spawned background daemon.
pub struct DaemonHandle {
    pub(super) paths: SessionPaths,
    pub(super) socket: PathBuf,
    pub(super) stop: Arc<AtomicBool>,
    pub(super) audit: Arc<AuditLog>,
    pub(super) state: Arc<Mutex<SessionState>>,
    pub(super) threads: Vec<JoinHandle<()>>,
}

impl DaemonHandle {
    /// Returns the bound Unix socket path.
    #[must_use]
    pub fn socket_path(&self) -> &Path {
        &self.socket
    }

    /// Returns a snapshot of audited denial entries.
    #[must_use]
    pub fn audit_entries(&self) -> Vec<String> {
        self.audit.snapshot()
    }

    /// Requests stop and waits until the protocol shutdown flag is set.
    pub fn wait(self) -> Result<(), DaemonError> {
        while !self.stop.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(20));
        }
        self.finish()
    }

    /// Signals stop, joins background threads, removes the socket and saves state.
    pub fn shutdown(self) -> Result<(), DaemonError> {
        self.stop.store(true, Ordering::SeqCst);
        self.finish()
    }

    fn finish(mut self) -> Result<(), DaemonError> {
        for handle in self.threads.drain(..) {
            handle
                .join()
                .map_err(|_| DaemonError::Background("thread panicked".into()))?;
        }
        let _ = std::fs::remove_file(&self.socket);
        let state = lock_state(&self.state);
        state.save_to(&self.paths)?;
        Ok(())
    }
}

impl Drop for DaemonHandle {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = std::fs::remove_file(&self.socket);
    }
}

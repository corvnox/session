// SPDX-License-Identifier: GPL-3.0-or-later

//! Daemon startup wiring.

use std::sync::atomic::{AtomicBool, AtomicUsize};
use std::sync::{Arc, Mutex};

use super::super::context::ConnectionContext;
use super::super::error::DaemonError;
use super::super::state::SessionState;
use super::bind::bind_listener;
use super::config::DaemonConfig;
use super::handle::DaemonHandle;
use super::threads::{spawn_accept, spawn_pump};
use crate::ipc::AuditLog;
use crate::ipc::auth::TokenStore;

/// Daemon launcher.
pub struct Daemon;

impl Daemon {
    /// Binds the local socket, restores state and starts pump/accept threads.
    pub fn spawn(config: DaemonConfig) -> Result<DaemonHandle, DaemonError> {
        config.paths.ensure_root()?;
        let tokens = Arc::new(TokenStore::load_or_create(&config.paths.auth_file())?);
        let socket = config.paths.socket_file();
        let listener = bind_listener(&socket)?;
        let state = Arc::new(Mutex::new(SessionState::load_or_empty(
            &config.paths.state_file(),
            config.output_limit,
        )));
        let audit = Arc::new(AuditLog::new());
        let stop = Arc::new(AtomicBool::new(false));
        let active = Arc::new(AtomicUsize::new(0));
        let context = Arc::new(ConnectionContext {
            state: Arc::clone(&state),
            tokens,
            audit: Arc::clone(&audit),
            stop: Arc::clone(&stop),
            paths: config.paths.clone(),
            poll_interval: config.poll_interval,
        });
        let pump = spawn_pump(Arc::clone(&state), Arc::clone(&stop), config.poll_interval);
        let accept = spawn_accept(
            listener,
            context,
            Arc::clone(&stop),
            active,
            config.max_clients,
        );
        Ok(DaemonHandle {
            paths: config.paths,
            socket,
            stop,
            audit,
            state,
            threads: vec![accept, pump],
        })
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared daemon connection context and state lock helper.

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use crate::ipc::AuditLog;
use crate::ipc::auth::TokenStore;
use crate::persist::SessionPaths;

use super::state::SessionState;

pub(super) struct ConnectionContext {
    pub(super) state: Arc<Mutex<SessionState>>,
    pub(super) tokens: Arc<TokenStore>,
    pub(super) audit: Arc<AuditLog>,
    pub(super) stop: Arc<AtomicBool>,
    pub(super) paths: SessionPaths,
    pub(super) poll_interval: Duration,
}

pub(super) fn lock_state(state: &Mutex<SessionState>) -> MutexGuard<'_, SessionState> {
    match state.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

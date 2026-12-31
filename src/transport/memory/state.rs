// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared in-memory transport state.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard};

use corvnox_platform::{ExitInfo, PtySize};

use super::super::bounds::MAX_MEMORY_BUFFER_BYTES;

#[derive(Debug, Default)]
pub(super) struct MemoryState {
    pub(super) output: VecDeque<Vec<u8>>,
    pub(super) written: Vec<u8>,
    pub(super) resizes: Vec<PtySize>,
    pub(super) exit: Option<ExitInfo>,
    pub(super) killed: bool,
    pub(super) limit: usize,
}

/// Cloneable in-memory transport; cloned probes share the same state.
#[derive(Clone, Debug)]
pub struct MemoryTransport {
    pub(super) state: Arc<Mutex<MemoryState>>,
}

impl Default for MemoryTransport {
    fn default() -> Self {
        Self::new()
    }
}

impl MemoryTransport {
    /// Creates an empty transport with the default bounded buffer size.
    #[must_use]
    pub fn new() -> Self {
        Self::with_limit(MAX_MEMORY_BUFFER_BYTES)
    }

    /// Creates an empty transport with a custom write-buffer limit.
    #[must_use]
    pub fn with_limit(limit: usize) -> Self {
        Self {
            state: Arc::new(Mutex::new(MemoryState {
                limit,
                ..MemoryState::default()
            })),
        }
    }
}

pub(super) fn lock(state: &Mutex<MemoryState>) -> MutexGuard<'_, MemoryState> {
    match state.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

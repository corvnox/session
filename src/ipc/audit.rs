// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded in-memory audit log for denied and failed requests (no secrets).

use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard};

const MAX_AUDIT_ENTRIES: usize = 64;
const MAX_ENTRY_BYTES: usize = 240;

/// Fixed-capacity audit log recording denials without tokens or payloads.
#[derive(Debug, Default)]
pub struct AuditLog {
    entries: Mutex<VecDeque<String>>,
}

impl AuditLog {
    /// Creates an empty audit log.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends a sanitized entry, evicting the oldest when full.
    pub fn record(&self, entry: impl Into<String>) {
        let mut text = entry.into();
        text.retain(|ch| !ch.is_control());
        if text.len() > MAX_ENTRY_BYTES {
            text.truncate(MAX_ENTRY_BYTES);
        }
        let mut guard = lock(&self.entries);
        if guard.len() >= MAX_AUDIT_ENTRIES {
            guard.pop_front();
        }
        guard.push_back(text);
    }

    /// Returns a snapshot of recorded entries in insertion order.
    #[must_use]
    pub fn snapshot(&self) -> Vec<String> {
        lock(&self.entries).iter().cloned().collect()
    }
}

fn lock(mutex: &Mutex<VecDeque<String>>) -> MutexGuard<'_, VecDeque<String>> {
    match mutex.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

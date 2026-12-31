// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared state for the bounded stdio transport.

use std::collections::VecDeque;
use std::process::{Child, ExitStatus};
use std::sync::atomic::AtomicBool;
use std::sync::{Condvar, Mutex, MutexGuard};

use corvnox_platform::{ExitInfo, PtySize};

/// Buffered output, queued input and stream-closed flags.
#[derive(Debug, Default)]
pub(super) struct Buffers {
    pub(super) output: VecDeque<u8>,
    pub(super) input: VecDeque<u8>,
    pub(super) output_eof: bool,
    pub(super) input_closed: bool,
}

pub(super) struct StdioShared {
    pub(super) buffers: Mutex<Buffers>,
    pub(super) ready: Condvar,
    pub(super) child: Mutex<Child>,
    pub(super) exit: Mutex<Option<ExitInfo>>,
    pub(super) size: Mutex<PtySize>,
    pub(super) stopped: AtomicBool,
}

impl StdioShared {
    pub(super) fn new(child: Child, size: PtySize) -> Self {
        Self {
            buffers: Mutex::new(Buffers::default()),
            ready: Condvar::new(),
            child: Mutex::new(child),
            exit: Mutex::new(None),
            size: Mutex::new(size),
            stopped: AtomicBool::new(false),
        }
    }
}

pub(super) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    match mutex.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

pub(super) fn wait<'a, T>(condvar: &Condvar, guard: MutexGuard<'a, T>) -> MutexGuard<'a, T> {
    match condvar.wait(guard) {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

pub(super) fn exit_from_status(status: &ExitStatus) -> ExitInfo {
    if let Some(code) = status.code() {
        return ExitInfo::exited(code);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        if let Some(signal) = status.signal() {
            return ExitInfo::signaled(signal);
        }
    }
    ExitInfo::signaled(0)
}

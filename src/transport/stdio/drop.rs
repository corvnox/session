// SPDX-License-Identifier: GPL-3.0-or-later

//! Drop cleanup for stdio transport worker threads and child process.

use std::sync::atomic::Ordering;

use super::command::SshStdio;

impl Drop for SshStdio {
    fn drop(&mut self) {
        self.shared.stopped.store(true, Ordering::SeqCst);
        self.shared.ready.notify_all();
        if let Ok(mut child) = self.shared.child.lock()
            && matches!(child.try_wait(), Ok(None))
        {
            let _ = child.kill();
            let _ = child.try_wait();
        }
        self.shared.ready.notify_all();
    }
}

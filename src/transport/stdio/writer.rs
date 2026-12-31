// SPDX-License-Identifier: GPL-3.0-or-later

//! Writer thread draining the bounded input queue into child stdin.

use std::io::Write;
use std::process::ChildStdin;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread;

use super::shared::{StdioShared, lock, wait};

const WRITE_CHUNK_BYTES: usize = 8192;

pub(super) fn spawn_writer(shared: Arc<StdioShared>, mut stdin: ChildStdin) {
    let _ = thread::Builder::new()
        .name("corvnox-stdio-write".into())
        .spawn(move || {
            loop {
                let chunk = {
                    let mut guard = lock(&shared.buffers);
                    loop {
                        if shared.stopped.load(Ordering::SeqCst) || guard.input_closed {
                            return;
                        }
                        if !guard.input.is_empty() {
                            break;
                        }
                        guard = wait(&shared.ready, guard);
                    }
                    let take = guard.input.len().min(WRITE_CHUNK_BYTES);
                    guard.input.drain(..take).collect::<Vec<u8>>()
                };
                if stdin.write_all(&chunk).is_err() {
                    lock(&shared.buffers).input_closed = true;
                    shared.ready.notify_all();
                    return;
                }
            }
        });
}

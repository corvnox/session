// SPDX-License-Identifier: GPL-3.0-or-later

//! Reader thread filling the bounded output buffer with backpressure.

use std::io::Read;
use std::process::ChildStdout;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread;

use super::super::bounds::MAX_SSH_BUFFER_BYTES;
use super::shared::{StdioShared, lock, wait};

pub(super) fn spawn_reader(shared: Arc<StdioShared>, mut stdout: ChildStdout) {
    let _ = thread::Builder::new()
        .name("corvnox-stdio-read".into())
        .spawn(move || {
            let mut buffer = [0_u8; 4096];
            loop {
                match stdout.read(&mut buffer) {
                    Ok(0) => {
                        lock(&shared.buffers).output_eof = true;
                        shared.ready.notify_all();
                        break;
                    }
                    Ok(count) => {
                        let mut guard = lock(&shared.buffers);
                        while !shared.stopped.load(Ordering::SeqCst)
                            && guard.output.len().saturating_add(count) > MAX_SSH_BUFFER_BYTES
                        {
                            guard = wait(&shared.ready, guard);
                        }
                        if shared.stopped.load(Ordering::SeqCst) {
                            break;
                        }
                        guard.output.extend(buffer[..count].iter().copied());
                        drop(guard);
                        shared.ready.notify_all();
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
                    Err(_) => {
                        lock(&shared.buffers).output_eof = true;
                        shared.ready.notify_all();
                        break;
                    }
                }
            }
        });
}

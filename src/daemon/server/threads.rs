// SPDX-License-Identifier: GPL-3.0-or-later

//! Daemon pump and accept thread loops with bounded clients.

use std::os::unix::net::UnixListener;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use super::super::connection;
use super::super::context::{ConnectionContext, lock_state};
use super::super::state::SessionState;

pub(super) fn spawn_pump(
    state: Arc<Mutex<SessionState>>,
    stop: Arc<AtomicBool>,
    interval: Duration,
) -> JoinHandle<()> {
    thread::spawn(move || {
        while !stop.load(Ordering::Relaxed) {
            lock_state(&state).pump_all();
            thread::sleep(interval);
        }
    })
}

struct ActiveClient(Arc<AtomicUsize>);

impl Drop for ActiveClient {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

pub(super) fn spawn_accept(
    listener: UnixListener,
    context: Arc<ConnectionContext>,
    stop: Arc<AtomicBool>,
    active: Arc<AtomicUsize>,
    max_clients: usize,
) -> JoinHandle<()> {
    thread::spawn(move || {
        let limit = max_clients.max(1);
        while !stop.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((stream, _)) => {
                    if active.fetch_add(1, Ordering::SeqCst) >= limit {
                        active.fetch_sub(1, Ordering::SeqCst);
                        drop(stream);
                        continue;
                    }
                    let context = Arc::clone(&context);
                    let active = Arc::clone(&active);
                    let _ = thread::Builder::new()
                        .name("corvnox-client".into())
                        .spawn(move || {
                            let _guard = ActiveClient(active);
                            connection::serve(stream, &context);
                        });
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(2));
                }
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
                Err(_) => break,
            }
        }
    })
}

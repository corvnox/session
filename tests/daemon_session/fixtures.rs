// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use corvnox_session::daemon::{Daemon, DaemonConfig, DaemonHandle};
use corvnox_session::ipc::auth::TokenStore;
use corvnox_session::ipc::{Capability, ErrorCode, IpcClient, IpcError};
use corvnox_session::persist::SessionPaths;

pub(super) struct TempRoot {
    pub(super) path: PathBuf,
}

impl TempRoot {
    pub(super) fn new(tag: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "corvnox-daemon-{tag}-{}-{nanos}",
            std::process::id()
        ));
        std::fs::create_dir_all(&path).unwrap();
        Self { path }
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

pub(super) fn paths(root: &TempRoot) -> SessionPaths {
    SessionPaths::with_root(&root.path)
}

pub(super) fn start(root: &TempRoot) -> DaemonHandle {
    start_with_limit(root, 64 * 1024)
}

pub(super) fn start_with_limit(root: &TempRoot, limit: usize) -> DaemonHandle {
    let config = DaemonConfig::new(paths(root))
        .with_poll_interval(Duration::from_millis(2))
        .with_output_limit(limit);
    Daemon::spawn(config).expect("spawn daemon")
}

pub(super) fn connect(
    root: &TempRoot,
    token_cap: Capability,
    requested: Capability,
) -> Result<IpcClient, IpcError> {
    let store = TokenStore::load(&paths(root).auth_file())?;
    let token = store.token_for(token_cap).ok_or_else(|| IpcError::Denied {
        code: ErrorCode::Unauthorized,
        message: "missing fixture token".into(),
    })?;
    IpcClient::connect(&paths(root).socket_file(), token, requested)
}

pub(super) fn wait_output(client: &mut IpcClient, pane: u32, needle: &str) -> Vec<u8> {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let chunk = client.read_output(pane, 0, 60 * 1024).expect("read output");
        if String::from_utf8_lossy(&chunk.bytes).contains(needle) {
            return chunk.bytes;
        }
        assert!(Instant::now() < deadline, "timed out waiting for {needle}");
        thread::sleep(Duration::from_millis(5));
    }
}

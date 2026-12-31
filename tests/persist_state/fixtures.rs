// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use corvnox_session::layout::Layout;
use corvnox_session::persist::{PaneRecord, PersistedSession};

pub(super) struct TempDir(pub(super) PathBuf);

impl TempDir {
    pub(super) fn new(tag: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "corvnox-persist-{tag}-{}-{nanos}",
            std::process::id()
        ));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub(super) fn sample_state() -> PersistedSession {
    let mut layout = Layout::empty();
    layout.add_pane(1).unwrap();
    layout.add_pane(2).unwrap();
    PersistedSession {
        version: 1,
        layout,
        panes: vec![
            PaneRecord {
                id: 1,
                owner: 0,
                cols: 80,
                rows: 24,
                program: "/bin/sh".into(),
                args: vec!["-l".into(), "a b".into()],
                cwd: Some("/tmp/cwd%".into()),
            },
            PaneRecord {
                id: 2,
                owner: 1,
                cols: 100,
                rows: 30,
                program: "bash".into(),
                args: Vec::new(),
                cwd: None,
            },
        ],
    }
}

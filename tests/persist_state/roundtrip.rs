// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_session::persist::{SessionPaths, load_state};

use super::fixtures::{TempDir, sample_state};

#[test]
fn state_roundtrip_persists_layout_and_pane_records() {
    let dir = TempDir::new("roundtrip");
    let paths = SessionPaths::with_root(&dir.0);
    paths.ensure_root().unwrap();
    let state = sample_state();
    state.save_to_paths(&paths).unwrap();
    let path = paths.state_file();
    let loaded = load_state(&path).unwrap();
    assert_eq!(loaded, state);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }
    let entries: Vec<_> = std::fs::read_dir(&dir.0)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(entries.len(), 1);
}

#[test]
fn state_save_is_atomic_and_overwrites_previous_content() {
    let dir = TempDir::new("atomic");
    let paths = SessionPaths::with_root(&dir.0);
    paths.ensure_root().unwrap();
    let state = sample_state();
    state.save_to_paths(&paths).unwrap();
    let mut changed = state.clone();
    changed.panes[0].cols = 120;
    changed.save_to_paths(&paths).unwrap();
    let loaded = load_state(&paths.state_file()).unwrap();
    assert_eq!(loaded.panes[0].cols, 120);
    let entries: Vec<_> = std::fs::read_dir(&dir.0).unwrap().collect();
    assert_eq!(entries.len(), 1);
}

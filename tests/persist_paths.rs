// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::Path;

use corvnox_session::persist::{PersistError, SessionPaths};

#[test]
fn xdg_state_home_wins_when_absolute() {
    let paths = SessionPaths::resolve(
        Some(Path::new("/tmp/xdg-state-test")),
        Some(Path::new("/home/alice")),
    )
    .unwrap();
    assert_eq!(paths.root(), Path::new("/tmp/xdg-state-test/corvnox"));
    assert_eq!(
        paths.state_file(),
        Path::new("/tmp/xdg-state-test/corvnox/session.state")
    );
    assert_eq!(
        paths.socket_file(),
        Path::new("/tmp/xdg-state-test/corvnox/session.sock")
    );
    assert_eq!(
        paths.auth_file(),
        Path::new("/tmp/xdg-state-test/corvnox/auth.tokens")
    );
}

#[test]
fn relative_xdg_falls_back_to_home_state() {
    let paths = SessionPaths::resolve(
        Some(Path::new("relative/state")),
        Some(Path::new("/home/alice")),
    )
    .unwrap();
    assert_eq!(paths.root(), Path::new("/home/alice/.local/state/corvnox"));
    let empty = SessionPaths::resolve(Some(Path::new("")), Some(Path::new("/home/alice"))).unwrap();
    assert_eq!(empty.root(), Path::new("/home/alice/.local/state/corvnox"));
}

#[test]
fn missing_or_relative_home_is_rejected() {
    assert!(matches!(
        SessionPaths::resolve(None, None),
        Err(PersistError::NoStateDir)
    ));
    assert!(matches!(
        SessionPaths::resolve(None, Some(Path::new("relative"))),
        Err(PersistError::NoStateDir)
    ));
}

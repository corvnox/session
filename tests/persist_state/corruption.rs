// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::Path;

use corvnox_session::persist::{MAX_STATE_BYTES, PersistError, PersistedSession, load_state};

use super::fixtures::{TempDir, sample_state};

#[test]
fn corrupt_and_oversized_state_files_are_rejected() {
    let dir = TempDir::new("corrupt");
    let path = dir.0.join("state");
    std::fs::write(&path, b"not a state file").unwrap();
    assert!(matches!(load_state(&path), Err(PersistError::Corrupt(_))));
    std::fs::write(&path, vec![b'x'; MAX_STATE_BYTES + 1]).unwrap();
    assert!(matches!(
        load_state(&path),
        Err(PersistError::TooLarge { .. })
    ));
    assert!(PersistedSession::load(Path::new("/nonexistent/state")).is_err());
}

#[test]
fn validation_rejects_wrong_version_and_duplicate_panes() {
    let mut invalid = sample_state();
    invalid.version = 7;
    assert!(invalid.validate().is_err());
    let mut duplicate = sample_state();
    duplicate.panes[1].id = 1;
    assert!(duplicate.validate().is_err());
    let mut zero_dim = sample_state();
    zero_dim.panes[0].rows = 0;
    assert!(zero_dim.validate().is_err());
    let mut too_many_args = sample_state();
    too_many_args.panes[0].args = vec!["x".into(); 33];
    assert!(too_many_args.validate().is_err());
}

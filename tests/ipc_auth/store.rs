// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_session::ipc::auth::TokenStore;
use corvnox_session::ipc::{Capability, ClientIdentity};

use super::fixtures::TempDir;

#[test]
fn token_store_roundtrips_mode_0600_and_clamps_capabilities() {
    let dir = TempDir::new("store");
    let path = dir.0.join("auth.tokens");
    let store = TokenStore::generate().unwrap();
    assert_eq!(store.records().len(), 3);
    store.save(&path).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }
    let loaded = TokenStore::load(&path).unwrap();
    assert_eq!(loaded, store);
    let own = store.token_for(Capability::OwnPane).unwrap();
    let identity = loaded.authenticate(own, Capability::Control).unwrap();
    assert_eq!(
        identity,
        ClientIdentity {
            capability: Capability::OwnPane,
            owner: 1
        }
    );
    let control = store.token_for(Capability::Control).unwrap();
    let identity = loaded.authenticate(control, Capability::ReadOnly).unwrap();
    assert_eq!(identity.capability, Capability::ReadOnly);
    assert!(
        loaded
            .authenticate("deadbeef", Capability::Control)
            .is_none()
    );
    let created = TokenStore::load_or_create(&path).unwrap();
    assert_eq!(created, store);
}

// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_session::ipc::auth::TokenStore;
use corvnox_session::ipc::payload::NewSpec;
use corvnox_session::ipc::{Capability, ErrorCode, IpcClient, IpcError};

use super::fixtures::{TempRoot, connect, paths, start, wait_output};

#[test]
fn capabilities_are_enforced_and_denials_are_audited() {
    let root = TempRoot::new("caps");
    let handle = start(&root);
    let mut control = connect(&root, Capability::Control, Capability::Control).unwrap();
    let spec = NewSpec {
        cols: 80,
        rows: 24,
        program: "/bin/sh".into(),
        args: Vec::new(),
    };
    let control_pane = control.new_pane(&spec).unwrap();
    control
        .send_input(control_pane, b"printf 'cap-token\\n'\n")
        .unwrap();
    wait_output(&mut control, control_pane, "cap-token");

    let mut own = connect(&root, Capability::OwnPane, Capability::Control).unwrap();
    assert_eq!(own.granted_capability(), Capability::OwnPane);
    assert!(own.list().is_ok());
    let own_pane = own.new_pane(&spec).unwrap();
    let listed = control.list().unwrap();
    let row = listed.iter().find(|row| row.id == own_pane).unwrap();
    assert_eq!(row.owner, 1);
    assert!(matches!(
        own.send_input(control_pane, b"x"),
        Err(IpcError::Denied {
            code: ErrorCode::Forbidden,
            ..
        })
    ));
    assert!(matches!(
        own.close(control_pane),
        Err(IpcError::Denied {
            code: ErrorCode::Forbidden,
            ..
        })
    ));
    own.send_input(own_pane, b"printf 'own-token\\n'\n")
        .unwrap();
    wait_output(&mut own, own_pane, "own-token");
    own.resize(own_pane, 90, 25).unwrap();
    own.close(own_pane).unwrap();

    let mut read_only = connect(&root, Capability::ReadOnly, Capability::Control).unwrap();
    assert_eq!(read_only.granted_capability(), Capability::ReadOnly);
    assert!(read_only.list().is_ok());
    assert!(read_only.read_output(control_pane, 0, 4096).is_ok());
    assert!(read_only.attach(control_pane, 0, 4096, false).is_ok());
    assert!(matches!(
        read_only.send_input(control_pane, b"x"),
        Err(IpcError::Denied {
            code: ErrorCode::Forbidden,
            ..
        })
    ));
    assert!(matches!(
        read_only.new_pane(&spec),
        Err(IpcError::Denied {
            code: ErrorCode::Forbidden,
            ..
        })
    ));

    let store = TokenStore::load(&paths(&root).auth_file()).unwrap();
    let bad = IpcClient::connect(&paths(&root).socket_file(), "deadbeef", Capability::Control);
    assert!(matches!(
        bad,
        Err(IpcError::Denied {
            code: ErrorCode::Unauthorized,
            ..
        })
    ));
    let audit = handle.audit_entries();
    assert!(audit.iter().any(|entry| entry.contains("deny op=input")));
    assert!(audit.iter().all(|entry| {
        store
            .records()
            .iter()
            .all(|record| !entry.contains(&record.token))
    }));
    drop(read_only);
    drop(own);
    control.shutdown().unwrap();
    drop(control);
    handle.wait().unwrap();
}

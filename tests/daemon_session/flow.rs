// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_session::ipc::Capability;
use corvnox_session::ipc::payload::NewSpec;
use corvnox_session::persist::load_state;

use super::fixtures::{TempRoot, connect, paths, start, wait_output};

#[test]
fn daemon_persists_pane_across_detach_reattach_and_cli_operations() {
    let root = TempRoot::new("flow");
    let handle = start(&root);
    let mut control = connect(&root, Capability::Control, Capability::Control).unwrap();
    assert_eq!(control.granted_capability(), Capability::Control);
    let spec = NewSpec {
        cols: 80,
        rows: 24,
        program: "/bin/sh".into(),
        args: Vec::new(),
    };
    let pane = control.new_pane(&spec).unwrap();
    assert_eq!(pane, 1);
    control
        .send_input(pane, b"printf 'detach-token\\n'\n")
        .unwrap();
    let snapshot = wait_output(&mut control, pane, "detach-token");
    assert!(String::from_utf8_lossy(&snapshot).contains("detach-token"));
    drop(control);

    let mut reattached = connect(&root, Capability::Control, Capability::Control).unwrap();
    let listed = reattached.list().unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, pane);
    assert_eq!(listed[0].owner, 0);
    let chunk = reattached.attach(pane, 0, 4096, false).unwrap();
    assert!(String::from_utf8_lossy(&chunk.bytes).contains("detach-token"));
    reattached.resize(pane, 100, 30).unwrap();
    let listed = reattached.list().unwrap();
    assert_eq!((listed[0].cols, listed[0].rows), (100, 30));
    let persisted = load_state(&paths(&root).state_file()).unwrap();
    assert_eq!(persisted.panes.len(), 1);
    assert_eq!(persisted.panes[0].program, "/bin/sh");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(paths(&root).state_file())
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600);
    }
    reattached.close(pane).unwrap();
    assert!(reattached.list().unwrap().is_empty());
    drop(reattached);
    let socket = paths(&root).socket_file();
    handle.shutdown().unwrap();
    assert!(!socket.exists());
    assert!(paths(&root).state_file().exists());
}

// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_session::ipc::Capability;
use corvnox_session::ipc::payload::NewSpec;

use super::fixtures::{TempRoot, connect, start, wait_output};

#[test]
fn daemon_restart_restores_persisted_pane_layout_and_shell() {
    let root = TempRoot::new("restore");
    let handle = start(&root);
    let mut control = connect(&root, Capability::Control, Capability::Control).unwrap();
    let spec = NewSpec {
        cols: 90,
        rows: 30,
        program: "/bin/sh".into(),
        args: Vec::new(),
    };
    let pane = control.new_pane(&spec).unwrap();
    control
        .send_input(pane, b"printf 'before-restart\\n'\n")
        .unwrap();
    wait_output(&mut control, pane, "before-restart");
    drop(control);
    handle.shutdown().unwrap();

    let restarted = start(&root);
    let mut control = connect(&root, Capability::Control, Capability::Control).unwrap();
    let listed = control.list().unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, pane);
    assert_eq!((listed[0].cols, listed[0].rows), (90, 30));
    control
        .send_input(pane, b"printf 'after-restart\\n'\n")
        .unwrap();
    wait_output(&mut control, pane, "after-restart");
    control.close(pane).unwrap();
    drop(control);
    restarted.shutdown().unwrap();
}

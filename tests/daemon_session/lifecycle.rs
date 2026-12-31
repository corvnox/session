// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_session::daemon::{Daemon, DaemonConfig, DaemonError};
use corvnox_session::ipc::Capability;
use corvnox_session::ipc::payload::NewSpec;

use super::fixtures::{TempRoot, connect, paths, start, start_with_limit, wait_output};

#[test]
fn second_daemon_on_same_socket_is_rejected() {
    let root = TempRoot::new("running");
    let handle = start(&root);
    let error = Daemon::spawn(DaemonConfig::new(paths(&root)))
        .err()
        .expect("must fail");
    assert!(matches!(error, DaemonError::AlreadyRunning));
    handle.shutdown().unwrap();
}

#[test]
fn daemon_output_buffer_is_bounded_and_reports_dropped_bytes() {
    let root = TempRoot::new("bounded");
    let handle = start_with_limit(&root, 64);
    let mut control = connect(&root, Capability::Control, Capability::Control).unwrap();
    let spec = NewSpec {
        cols: 80,
        rows: 24,
        program: "/bin/sh".into(),
        args: Vec::new(),
    };
    let pane = control.new_pane(&spec).unwrap();
    control
        .send_input(
            pane,
            b"i=0; while [ $i -lt 10 ]; do printf '%0100d' 1; i=$((i+1)); done; printf '\\nTAIL\\n'\n",
        )
        .unwrap();
    let bytes = wait_output(&mut control, pane, "TAIL");
    assert!(String::from_utf8_lossy(&bytes).contains("TAIL"));
    let listed = control.list().unwrap();
    assert!(listed[0].buffered <= 64);
    assert!(listed[0].base_offset > 0);
    let chunk = control.read_output(pane, 0, 4096).unwrap();
    assert!(chunk.dropped > 0);
    assert!(chunk.bytes.len() <= 64);
    drop(control);
    handle.shutdown().unwrap();
}

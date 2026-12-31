// SPDX-License-Identifier: GPL-3.0-or-later

use std::thread;
use std::time::{Duration, Instant};

use corvnox_session::ipc::payload::NewSpec;
use corvnox_session::ipc::{Capability, IpcError};

use super::fixtures::{TempRoot, connect, start};

#[test]
fn attach_follow_streams_events_after_snapshot() {
    let root = TempRoot::new("stream");
    let handle = start(&root);
    let mut control = connect(&root, Capability::Control, Capability::Control).unwrap();
    let spec = NewSpec {
        cols: 80,
        rows: 24,
        program: "/bin/sh".into(),
        args: Vec::new(),
    };
    let pane = control.new_pane(&spec).unwrap();
    let mut streamer = connect(&root, Capability::Control, Capability::Control).unwrap();
    let snapshot = streamer.attach(pane, 0, 4096, true).unwrap();
    assert!(snapshot.next >= snapshot.offset);
    streamer
        .set_read_timeout(Some(Duration::from_millis(250)))
        .unwrap();
    control
        .send_input(pane, b"printf 'follow-token\\n'\n")
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut collected = Vec::new();
    loop {
        match streamer.read_event() {
            Ok(event) => {
                assert_eq!(event.pane, pane);
                collected.extend_from_slice(&event.payload);
                if String::from_utf8_lossy(&collected).contains("follow-token") {
                    break;
                }
            }
            Err(IpcError::Timeout) => {}
            Err(error) => panic!("stream error: {error}"),
        }
        assert!(Instant::now() < deadline, "timed out waiting for event");
        thread::sleep(Duration::from_millis(5));
    }
    drop(streamer);
    drop(control);
    handle.shutdown().unwrap();
}

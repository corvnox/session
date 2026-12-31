// SPDX-License-Identifier: GPL-3.0-or-later

use std::thread;
use std::time::{Duration, Instant};

use super::fixtures::DaemonProcess;

#[test]
fn cli_controls_daemon_panes_and_shuts_down_gracefully() {
    let mut daemon = DaemonProcess::new("flow");
    let version = daemon.cli(&["version"]);
    assert!(version.status.success());
    assert!(String::from_utf8_lossy(&version.stdout).contains("protocol 1"));

    let new = daemon.cli(&["new", "--program", "/bin/sh"]);
    assert!(
        new.status.success(),
        "new: {}",
        String::from_utf8_lossy(&new.stderr)
    );
    let id_text = String::from_utf8_lossy(&new.stdout).trim().to_owned();
    let id: u32 = id_text.parse().expect("pane id");
    assert_eq!(id, 1);

    let list = daemon.cli(&["list"]);
    assert!(String::from_utf8_lossy(&list.stdout).contains("id=1"));
    let send = daemon.cli(&["send", "1", "printf 'cli-token\\n'"]);
    assert!(send.status.success());

    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let output = daemon.cli(&["attach", "1"]);
        assert!(output.status.success());
        if String::from_utf8_lossy(&output.stdout).contains("cli-token") {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "timed out waiting for attach output"
        );
        thread::sleep(Duration::from_millis(10));
    }

    let resize = daemon.cli(&["resize", "1", "100", "30"]);
    assert!(resize.status.success());
    let list = daemon.cli(&["list"]);
    let text = String::from_utf8_lossy(&list.stdout);
    assert!(text.contains("cols=100") && text.contains("rows=30"));

    let close = daemon.cli(&["close", "1"]);
    assert!(close.status.success());
    let list = daemon.cli(&["list"]);
    assert!(list.status.success());
    assert!(String::from_utf8_lossy(&list.stdout).trim().is_empty());

    let status = daemon.shutdown_and_wait();
    assert!(status.success(), "daemon exit status: {status}");
    assert!(!daemon.root.join("session.sock").exists());
    assert!(daemon.root.join("session.state").exists());
}

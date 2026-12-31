// SPDX-License-Identifier: GPL-3.0-or-later

use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use corvnox_input::KeyEvent;
use corvnox_session::Pane;

pub(super) fn app_available(app: &str) -> bool {
    Command::new("sh")
        .arg("-c")
        .arg(format!("command -v {app} >/dev/null 2>&1"))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

pub(super) fn screen_contains(pane: &Pane, needle: &str) -> bool {
    let rows = pane.screen().size().rows;
    (0..rows).any(|row| pane.screen().row_text(row).contains(needle))
}

pub(super) fn pump_until(pane: &mut Pane, needle: &str) {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let report = pane.pump().expect("pump");
        if screen_contains(pane, needle) {
            return;
        }
        assert!(
            report.exit.is_none(),
            "app exited before rendering {needle:?}"
        );
        assert!(
            Instant::now() < deadline,
            "timed out waiting for {needle:?}"
        );
        thread::sleep(Duration::from_millis(5));
    }
}

pub(super) fn pump_until_exit(pane: &mut Pane) {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let report = pane.pump().expect("pump");
        if let Some(exit) = report.exit {
            assert!(exit.success(), "unexpected exit: {exit:?}");
            return;
        }
        assert!(Instant::now() < deadline, "timed out waiting for app exit");
        thread::sleep(Duration::from_millis(5));
    }
}

pub(super) fn pump_until_exit_any(pane: &mut Pane) {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let report = pane.pump().expect("pump");
        if report.exit.is_some() {
            return;
        }
        assert!(Instant::now() < deadline, "timed out waiting for app exit");
        thread::sleep(Duration::from_millis(5));
    }
}

pub(super) fn key(ch: char) -> KeyEvent {
    KeyEvent::char(ch, Default::default())
}

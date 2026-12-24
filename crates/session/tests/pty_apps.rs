// SPDX-License-Identifier: GPL-3.0-or-later

use std::thread;
use std::time::{Duration, Instant};

use corvnox_input::{KeyCode, KeyEvent};
use corvnox_platform_unix::UnixBackend;
use corvnox_pty::{PtySize, SpawnSpec};
use corvnox_session::{Pane, SessionHost};

fn screen_contains(pane: &Pane, needle: &str) -> bool {
    let rows = pane.screen().size().rows;
    (0..rows).any(|row| pane.screen().row_text(row).contains(needle))
}

fn pump_until<F>(pane: &mut Pane, predicate: F)
where
    F: Fn(&Pane) -> bool,
{
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let report = pane.pump().expect("pump");
        if predicate(pane) {
            return;
        }
        let exited = report.eof && report.exit.is_some();
        assert!(!exited, "child exited before condition was met");
        assert!(Instant::now() < deadline, "timed out waiting for output");
        thread::sleep(Duration::from_millis(2));
    }
}

#[test]
fn shell_roundtrip_through_direct_host() {
    let spec = SpawnSpec::new("/bin/sh")
        .arg("-c")
        .arg("IFS= read -r line; printf 'got:%s\\n' \"$line\"")
        .size(PtySize::new(24, 80));
    let mut host = SessionHost::direct(&UnixBackend::new(), spec).expect("host");
    host.pane_mut().send_paste("hola\n").expect("paste");
    let exit = host.pane_mut().wait().expect("wait");
    assert!(exit.success(), "unexpected exit: {exit:?}");
    let report = host.pane_mut().pump().expect("pump");
    assert!(report.eof);
    assert!(
        screen_contains(host.pane(), "got:hola"),
        "screen missing output"
    );
}

#[test]
fn shell_sees_resize_after_session_resize() {
    let spec = SpawnSpec::new("/bin/sh")
        .arg("-c")
        .arg("printf 'ready\\n'; IFS= read -r _; stty size")
        .size(PtySize::new(24, 80));
    let mut host = SessionHost::spawn(&UnixBackend::new(), spec).expect("host");
    pump_until(host.pane_mut(), |pane| screen_contains(pane, "ready"));
    host.pane_mut().resize(132, 42).expect("resize");
    host.pane_mut()
        .send_key(&KeyEvent::new(KeyCode::Enter, Default::default()))
        .expect("enter");
    let exit = host.pane_mut().wait().expect("wait");
    assert!(exit.success(), "unexpected exit: {exit:?}");
    let report = host.pane_mut().pump().expect("pump");
    assert!(report.eof);
    assert!(
        screen_contains(host.pane(), "42 132"),
        "screen missing stty size"
    );
}

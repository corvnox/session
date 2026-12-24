// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind};
use corvnox_platform::{ReplayBackend, SpawnSpec};
use corvnox_session::SessionHost;

fn host(backend: &ReplayBackend, size: (u16, u16)) -> SessionHost {
    let spec = SpawnSpec::new("replay").size(corvnox_platform::PtySize::new(size.1, size.0));
    SessionHost::direct(backend, spec).expect("host")
}

#[test]
fn pump_feeds_kernel_and_syncs_modes() {
    let backend = ReplayBackend::new();
    backend.push_output(b"\x1b[?1hhello");
    let mut host = host(&backend, (80, 24));
    let report = host.pane_mut().pump().expect("pump");
    assert_eq!(report.output_bytes, 10);
    assert!(report.eof);
    assert!(host.pane().screen().row_text(0).starts_with("hello"));
    assert!(host.pane().terminal().modes().application_cursor_keys());

    host.pane_mut()
        .send_key(&KeyEvent::new(KeyCode::Up, Default::default()))
        .expect("key");
    assert_eq!(backend.written(), b"\x1bOA");
}

#[test]
fn kernel_protocol_reply_is_written_to_pty() {
    let backend = ReplayBackend::new();
    backend.push_output(b"\x1b[c");
    let mut host = host(&backend, (80, 24));
    let report = host.pane_mut().pump().expect("pump");
    assert_eq!(report.replies_queued, 1);
    assert_eq!(backend.written(), b"\x1b[?1;2c");
    assert_eq!(report.input_bytes_written, b"\x1b[?1;2c".len());
    assert_eq!(host.pane().pending_input_len(), 0);
}

#[test]
fn paste_focus_and_ime_follow_kernel_modes() {
    let backend = ReplayBackend::new();
    backend.push_output(b"\x1b[?2004h\x1b[?1004h");
    let mut host = host(&backend, (80, 24));
    let pane = host.pane_mut();
    pane.pump().expect("pump");
    pane.send_paste("hi\n").expect("paste");
    assert!(pane.send_focus(true).expect("focus in"));
    assert!(pane.send_focus(false).expect("focus out"));
    pane.send_ime_commit("é").expect("ime");

    let mut expected = Vec::from(&b"\x1b[200~hi\n\x1b[201~"[..]);
    expected.extend_from_slice(b"\x1b[I\x1b[O");
    expected.extend_from_slice("é".as_bytes());
    assert_eq!(backend.written(), expected);
}

#[test]
fn mouse_events_require_kernel_mode() {
    let backend = ReplayBackend::new();
    let mut host = host(&backend, (80, 24));
    let event = MouseEvent::new(
        MouseEventKind::Press,
        MouseButton::Left,
        Default::default(),
        Default::default(),
    );
    assert!(!host.pane_mut().send_mouse(&event).expect("mouse off"));
    assert!(backend.written().is_empty());

    backend.push_output(b"\x1b[?1000h\x1b[?1006h");
    host.pane_mut().pump().expect("pump");
    assert!(host.pane_mut().send_mouse(&event).expect("mouse on"));
    assert_eq!(backend.written(), b"\x1b[<0;1;1M");
}

#[test]
fn resize_updates_pty_and_kernel_grid() {
    let backend = ReplayBackend::new();
    let mut host = host(&backend, (80, 24));
    host.pane_mut().resize(100, 30).expect("resize");
    assert_eq!(
        backend.resizes(),
        vec![corvnox_platform::PtySize::new(30, 100)]
    );
    let size = host.pane().screen().size();
    assert_eq!((size.cols, size.rows), (100, 30));
    assert_eq!(host.pane().size(), corvnox_platform::PtySize::new(30, 100));
}

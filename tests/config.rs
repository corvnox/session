// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_kernel::TerminalConfig;
use corvnox_platform::{PtyBackend, PtySize, ReplayBackend, SpawnSpec};
use corvnox_session::{Pane, SessionHost};

fn numbered_lines(count: usize) -> Vec<u8> {
    let mut output = Vec::new();
    for index in 0..count {
        output.extend_from_slice(format!("line-{index}\r\n").as_bytes());
    }
    output
}

#[test]
fn direct_with_config_honors_scrollback_cap_and_pty_dimensions() {
    let backend = ReplayBackend::new();
    backend.push_output(numbered_lines(30));
    let size = PtySize::new(3, 20);
    let spec = SpawnSpec::new("replay").size(size);
    let mut config = TerminalConfig::new(1, 1);
    config.scrollback_lines = 5;

    let mut host = SessionHost::direct_with_config(&backend, spec, config).expect("host");
    host.pane_mut().pump().expect("pump");

    let screen_size = host.pane().screen().size();
    assert_eq!((screen_size.cols, screen_size.rows), (20, 3));
    assert_eq!(host.pane().screen().scrollback_len(), 5);
}

#[test]
fn pane_new_with_config_normalizes_dims_and_preserves_scrollback() {
    let backend = ReplayBackend::new();
    backend.push_output(numbered_lines(20));
    let size = PtySize::new(2, 16);
    let spec = SpawnSpec::new("replay").size(size);
    let handle = backend.spawn(&spec).expect("handle");
    let mut config = TerminalConfig::new(0, 0);
    config.scrollback_lines = 3;

    let mut pane = Pane::new_with_config(handle, size, config);
    pane.pump().expect("pump");
    let screen_size = pane.screen().size();
    assert_eq!((screen_size.cols, screen_size.rows), (16, 2));
    assert_eq!(pane.screen().scrollback_len(), 3);
}

#[test]
fn resize_preserves_scrollback_cap_and_policy() {
    let backend = ReplayBackend::new();
    backend.push_output(numbered_lines(30));
    let spec = SpawnSpec::new("replay").size(PtySize::new(3, 20));
    let mut config = TerminalConfig::new(20, 3);
    config.scrollback_lines = 4;
    config.policy.decrqcra = true;

    let mut host = SessionHost::spawn_with_config(&backend, spec, config).expect("host");
    host.pane_mut().pump().expect("pump");
    assert_eq!(host.pane().screen().scrollback_len(), 4);

    host.pane_mut().resize(30, 10).expect("resize");
    backend.push_output(numbered_lines(30));
    host.pane_mut().pump().expect("pump");
    let screen_size = host.pane().screen().size();
    assert_eq!((screen_size.cols, screen_size.rows), (30, 10));
    assert_eq!(host.pane().screen().scrollback_len(), 4);

    backend.push_output(b"\x1b[1;0;1;1;1;1*y");
    let report = host.pane_mut().pump().expect("pump");
    assert_eq!(report.replies_queued, 1);
    assert!(backend.written().starts_with(b"\x1bP1!~"));
}

#[test]
fn direct_with_config_decrqcra_defaults_off_and_can_be_enabled() {
    let off_backend = ReplayBackend::new();
    off_backend.push_output(b"\x1b[1;0;1;1;1;1*y");
    let spec = SpawnSpec::new("replay").size(PtySize::new(24, 80));
    let mut off = SessionHost::direct_with_config(&off_backend, spec, TerminalConfig::new(80, 24))
        .expect("host");
    let report = off.pane_mut().pump().expect("pump");
    assert_eq!(report.replies_queued, 0);
    assert!(off_backend.written().is_empty());

    let on_backend = ReplayBackend::new();
    on_backend.push_output(b"\x1b[1;0;1;1;1;1*y");
    let spec = SpawnSpec::new("replay").size(PtySize::new(24, 80));
    let mut config = TerminalConfig::new(80, 24);
    config.policy.decrqcra = true;
    let mut on = SessionHost::direct_with_config(&on_backend, spec, config).expect("host");
    let report = on.pane_mut().pump().expect("pump");
    assert_eq!(report.replies_queued, 1);
    assert!(on_backend.written().starts_with(b"\x1bP1!~"));
    assert_eq!(
        report.input_bytes_written,
        on_backend.written().len(),
        "reply must be flushed to the PTY"
    );
}

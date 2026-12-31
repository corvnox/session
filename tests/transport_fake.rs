// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_platform::{PtyHandle, PtySize, ReplayBackend, SpawnSpec, WriteOutcome};
use corvnox_session::{LocalPty, MemoryTransport, Pane, SessionError, Transport, TransportKind};

#[test]
fn memory_transport_roundtrips_output_input_resize_and_exit() {
    let transport = MemoryTransport::new();
    let probe = transport.clone();
    assert_eq!(transport.kind(), TransportKind::Memory);
    probe.push_output(b"hello-memory");
    probe.finish(corvnox_platform::ExitInfo::exited(0));
    let size = PtySize::new(24, 80);
    let mut pane = Pane::new(Box::new(transport), size);
    let mut raw = Vec::new();
    let report = pane.pump_with_output(&mut raw).unwrap();
    assert_eq!(raw, b"hello-memory");
    assert_eq!(report.output_bytes, 12);
    pane.send_protocol_reply(b"input").unwrap();
    assert_eq!(probe.written(), b"input");
    pane.resize(100, 30).unwrap();
    assert_eq!(probe.resizes(), vec![PtySize::new(30, 100)]);
    assert!(report.exit.is_some());
}

#[test]
fn memory_transport_applies_bounded_write_limit() {
    let transport = MemoryTransport::with_limit(4);
    let mut handle = transport.clone();
    assert_eq!(handle.write(b"abcd").unwrap(), WriteOutcome::Written(4));
    assert_eq!(handle.write(b"x").unwrap(), WriteOutcome::WouldBlock);
    assert_eq!(transport.written(), b"abcd");
}

#[test]
fn blocked_transport_surfaces_pending_input_backpressure() {
    let transport = MemoryTransport::with_limit(0);
    let mut handle = transport.clone();
    assert_eq!(handle.write(b"x").unwrap(), WriteOutcome::WouldBlock);
    let mut pane = Pane::new(Box::new(transport), PtySize::new(24, 80));
    let chunk = vec![b'x'; corvnox_session::MAX_PENDING_INPUT_BYTES];
    pane.send_protocol_reply(&chunk).unwrap();
    let error = pane.send_protocol_reply(b"y").unwrap_err();
    assert!(matches!(error, SessionError::InputBackpressure { .. }));
}

#[test]
fn local_pty_transport_wraps_platform_handle() {
    let backend = ReplayBackend::new();
    backend.push_output(b"local-pty");
    let spec = SpawnSpec::new("replay").size(PtySize::new(24, 80));
    let transport = LocalPty::spawn(&backend, &spec).unwrap();
    assert_eq!(transport.kind(), TransportKind::LocalPty);
    let mut pane = Pane::new(Box::new(transport), PtySize::new(24, 80));
    let mut raw = Vec::new();
    pane.pump_with_output(&mut raw).unwrap();
    assert_eq!(raw, b"local-pty");
    pane.send_protocol_reply(b"ok").unwrap();
    assert_eq!(backend.written(), b"ok");
}

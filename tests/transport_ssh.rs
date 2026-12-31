// SPDX-License-Identifier: GPL-3.0-or-later

use std::thread;
use std::time::{Duration, Instant};

use corvnox_platform::{PtyHandle, ReadOutcome, WriteOutcome};
use corvnox_session::Transport;
use corvnox_session::transport::{MAX_STDIO_WRITE_BYTES, SshStdio};

fn read_until(handle: &mut SshStdio, needle: &str, collected: &mut Vec<u8>) {
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut buffer = [0_u8; 1024];
    loop {
        match handle.read(&mut buffer).expect("read stdio") {
            ReadOutcome::Data(count) => collected.extend_from_slice(&buffer[..count]),
            ReadOutcome::WouldBlock => thread::sleep(Duration::from_millis(2)),
            ReadOutcome::Eof => {}
        }
        if String::from_utf8_lossy(collected).contains(needle) {
            return;
        }
        assert!(Instant::now() < deadline, "timed out waiting for {needle}");
    }
}

#[test]
fn stdio_command_roundtrips_bounded_io() {
    let args = vec!["-c".to_owned(), "printf 'ssh-ready\\n'; cat".to_owned()];
    let mut transport = SshStdio::command("/bin/sh", &args).expect("spawn fake stdio");
    let mut collected = Vec::new();
    read_until(&mut transport, "ssh-ready", &mut collected);
    assert_eq!(transport.kind(), corvnox_session::TransportKind::SshStdio);
    assert_eq!(
        transport.write(b"ping\n").unwrap(),
        WriteOutcome::Written(5)
    );
    read_until(&mut transport, "ping", &mut collected);
    let oversized = vec![b'x'; MAX_STDIO_WRITE_BYTES + 1];
    assert_eq!(
        transport.write(&oversized).unwrap(),
        WriteOutcome::WouldBlock
    );
    transport.kill().unwrap();
}

#[test]
fn stdio_command_reports_exit_and_validates_ssh_host() {
    let args = vec!["-c".to_owned(), "exit 0".to_owned()];
    let mut transport = SshStdio::command("/bin/sh", &args).expect("spawn shell");
    let exit = transport.wait().expect("wait");
    assert!(exit.success());
    assert!(SshStdio::ssh("-oProxyCommand=bad", None).is_err());
    assert!(SshStdio::ssh("bad host", None).is_err());
}

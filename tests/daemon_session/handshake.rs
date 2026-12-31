// SPDX-License-Identifier: GPL-3.0-or-later

use std::os::unix::net::UnixStream;
use std::time::Duration;

use corvnox_session::ipc::ProtocolStream;
use corvnox_session::ipc::auth::TokenStore;

use super::fixtures::{TempRoot, paths, start};

fn send_hello(root: &TempRoot, line: &str) -> String {
    let stream = UnixStream::connect(paths(root).socket_file()).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    let mut io = ProtocolStream::new(stream);
    io.write_frame(line, &[], 0).unwrap();
    io.read_line().unwrap()
}

#[test]
fn handshake_denies_bad_versions_tokens_and_malformed_hello() {
    let root = TempRoot::new("handshake");
    let handle = start(&root);
    let store = TokenStore::load(&paths(&root).auth_file()).unwrap();
    let token = store
        .token_for(corvnox_session::ipc::Capability::Control)
        .unwrap();
    let reply = send_hello(&root, &format!("HELLO 99 control {token}"));
    assert_eq!(reply, "DENY version");
    let reply = send_hello(&root, "HELLO 1 control deadbeef");
    assert_eq!(reply, "DENY unauthorized");
    let reply = send_hello(&root, "not-a-hello");
    assert_eq!(reply, "DENY bad_request");
    let audit = handle.audit_entries();
    assert!(audit.iter().any(|entry| entry.contains("deny handshake")));
    assert!(audit.iter().any(|entry| entry.contains("deny auth")));
    handle.shutdown().unwrap();
}

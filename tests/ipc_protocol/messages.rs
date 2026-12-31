// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_session::ipc::protocol::{
    EventFrame, Hello, RequestFrame, ResponseFrame, Welcome, read_deny, read_event, read_handshake,
    read_hello, read_request, read_response, read_welcome, write_deny, write_event, write_hello,
    write_request, write_response, write_welcome,
};
use corvnox_session::ipc::{
    Capability, ErrorCode, IpcError, Operation, PROTOCOL_VERSION, ProtocolStream,
};

use super::fixtures::pair;

#[test]
fn handshake_and_messages_roundtrip() {
    let (a, b) = pair();
    let mut writer = ProtocolStream::new(a);
    let mut reader = ProtocolStream::new(b);
    let hello = Hello {
        version: PROTOCOL_VERSION,
        capability: Capability::OwnPane,
        token: "deadbeef".into(),
    };
    write_hello(&mut writer, &hello).unwrap();
    assert_eq!(read_hello(&mut reader).unwrap(), hello);
    let welcome = Welcome {
        version: PROTOCOL_VERSION,
        capability: Capability::ReadOnly,
    };
    write_welcome(&mut writer, &welcome).unwrap();
    assert_eq!(read_welcome(&mut reader).unwrap(), welcome);
    write_welcome(&mut writer, &welcome).unwrap();
    assert_eq!(read_handshake(&mut reader).unwrap(), welcome);
    write_deny(&mut writer, ErrorCode::Unauthorized).unwrap();
    let denied = read_deny(&mut reader).unwrap();
    assert!(matches!(
        denied,
        IpcError::Denied {
            code: ErrorCode::Unauthorized,
            ..
        }
    ));

    let request = RequestFrame {
        id: 7,
        operation: Operation::Input,
        payload: vec![1, 2, 3],
    };
    write_request(&mut writer, &request).unwrap();
    assert_eq!(read_request(&mut reader).unwrap(), request);
    let response = ResponseFrame::Ok {
        id: 7,
        payload: b"ok".to_vec(),
    };
    write_response(&mut writer, &response).unwrap();
    assert_eq!(read_response(&mut reader).unwrap(), response);
    let error = ResponseFrame::Err {
        id: 8,
        code: ErrorCode::Forbidden,
        message: "denied".into(),
    };
    write_response(&mut writer, &error).unwrap();
    assert_eq!(read_response(&mut reader).unwrap(), error);
    let event = EventFrame {
        pane: 2,
        offset: 10,
        payload: b"data".to_vec(),
    };
    write_event(&mut writer, &event).unwrap();
    assert_eq!(read_event(&mut reader).unwrap(), event);
}

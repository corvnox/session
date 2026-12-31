// SPDX-License-Identifier: GPL-3.0-or-later

use std::io::Write;
use std::net::Shutdown;

use corvnox_session::ipc::protocol::{RequestFrame, read_request, read_response, write_request};
use corvnox_session::ipc::{
    IpcError, MAX_LINE_BYTES, MAX_REQUEST_BYTES, Operation, ProtocolStream,
};

use super::fixtures::pair;

#[test]
fn framing_rejects_malformed_oversized_and_non_ascii_lines() {
    let (mut raw, b) = pair();
    raw.write_all(b"REQ 1 unknown 0\n").unwrap();
    let mut reader = ProtocolStream::new(b);
    assert!(matches!(
        read_request(&mut reader),
        Err(IpcError::Protocol(_))
    ));

    let (mut raw, b) = pair();
    raw.write_all(b"REQ 1 list 999999999\n").unwrap();
    let mut reader = ProtocolStream::new(b);
    assert!(matches!(
        read_request(&mut reader),
        Err(IpcError::TooLarge { .. })
    ));

    let (mut raw, b) = pair();
    raw.write_all(b"RESP 1 OK 5\nabc").unwrap();
    raw.shutdown(Shutdown::Write).unwrap();
    let mut reader = ProtocolStream::new(b);
    assert!(read_response(&mut reader).is_err());

    let (mut raw, b) = pair();
    raw.write_all(&vec![b'a'; MAX_LINE_BYTES + 10]).unwrap();
    let mut reader = ProtocolStream::new(b);
    assert!(matches!(
        read_response(&mut reader),
        Err(IpcError::TooLarge { .. })
    ));

    let (mut raw, b) = pair();
    raw.write_all(b"\xff\xfe\n").unwrap();
    let mut reader = ProtocolStream::new(b);
    assert!(matches!(
        read_response(&mut reader),
        Err(IpcError::Protocol(_))
    ));

    let (a, _b) = pair();
    let mut writer = ProtocolStream::new(a);
    assert!(matches!(
        write_request(
            &mut writer,
            &RequestFrame {
                id: 1,
                operation: Operation::List,
                payload: vec![0; MAX_REQUEST_BYTES + 1],
            }
        ),
        Err(IpcError::TooLarge { .. })
    ));
}

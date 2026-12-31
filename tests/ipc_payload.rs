// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_session::ipc::payload::{
    AttachSpec, NewSpec, OutputChunk, PaneInfo, ReadSpec, decode_attach, decode_input, decode_list,
    decode_new, decode_output, decode_pane, decode_read, decode_resize, encode_attach,
    encode_input, encode_list, encode_new, encode_output, encode_pane, encode_read, encode_resize,
};

#[test]
fn new_and_input_payloads_roundtrip() {
    let spec = NewSpec {
        cols: 100,
        rows: 30,
        program: "/bin/sh".into(),
        args: vec!["-c".into(), "echo hi %".into()],
    };
    let encoded = encode_new(&spec).unwrap();
    assert_eq!(decode_new(&encoded).unwrap(), spec);
    let input = encode_input(9, b"line1\nraw\x00bytes");
    let (pane, raw) = decode_input(&input).unwrap();
    assert_eq!(pane, 9);
    assert_eq!(raw, b"line1\nraw\x00bytes");
}

#[test]
fn pane_operation_payloads_roundtrip() {
    assert_eq!(
        decode_resize(&encode_resize(3, 80, 24)).unwrap(),
        (3, 80, 24)
    );
    assert_eq!(decode_pane(&encode_pane(4)).unwrap(), 4);
    let read = ReadSpec {
        pane: 2,
        offset: 55,
        max: 4096,
    };
    assert_eq!(decode_read(&encode_read(&read).unwrap()).unwrap(), read);
    let attach = AttachSpec {
        pane: 2,
        offset: 55,
        max: 4096,
        follow: true,
    };
    assert_eq!(
        decode_attach(&encode_attach(&attach).unwrap()).unwrap(),
        attach
    );
}

#[test]
fn list_and_output_payloads_roundtrip() {
    let rows = vec![
        PaneInfo {
            id: 1,
            cols: 80,
            rows: 24,
            owner: 0,
            alive: true,
            buffered: 12,
            base_offset: 4,
            end_offset: 16,
        },
        PaneInfo {
            id: 2,
            cols: 100,
            rows: 30,
            owner: 1,
            alive: false,
            buffered: 0,
            base_offset: 0,
            end_offset: 0,
        },
    ];
    assert_eq!(decode_list(&encode_list(&rows)).unwrap(), rows);
    let chunk = OutputChunk {
        offset: 10,
        next: 15,
        dropped: 3,
        bytes: b"hello".to_vec(),
    };
    assert_eq!(decode_output(&encode_output(&chunk)).unwrap(), chunk);
}

#[test]
fn invalid_payloads_return_errors() {
    assert!(decode_new(b"0 24 =/bin/sh 0").is_err());
    assert!(decode_new(b"80 24 =/bin/sh 999").is_err());
    assert!(decode_new(b"80 24 =%ZZ 0").is_err());
    assert!(decode_input(b"no-newline").is_err());
    assert!(decode_input(b"0\nx").is_err());
    assert!(decode_resize(b"1 0 24").is_err());
    assert!(decode_pane(b"0").is_err());
    assert!(decode_read(b"1 0 99999999").is_err());
    assert!(decode_attach(b"1 0 10 2").is_err());
    assert!(decode_list(b"1 2 3").is_err());
    assert!(decode_output(b"10 11 0\nhi").is_err());
    assert!(decode_output(b"bad").is_err());
}

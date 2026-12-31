// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_session::ipc::payload::{
    decode_attach, decode_input, decode_list, decode_new, decode_output, decode_pane, decode_read,
    decode_resize,
};

#[test]
fn decoders_survive_adversarial_inputs_without_panicking() {
    let cases: &[&[u8]] = &[
        b"",
        b" ",
        b"\x00\xff\xfe",
        b"-1 -1 -1",
        b"999999999999999999999999999999999 1 1",
        b"4294967295 4294967295 4294967295 4294967295",
        b"=%=%=%=%",
        b"80 24 =%00%ff%0a 0",
        b"1 0 1 0 1 0 1 0\n",
        b"1 2 3 4 5 6 7 8\n1 2 3 4 5 6 7 8\n",
        b"1 2 3 4 2 1 0\n",
        b"18446744073709551615 18446744073709551615 0\n",
        b"1 0 18446744073709551615 0\n",
        b"1 0 5 1\n",
        b"1\n",
        b"0\n",
        b"1 2 3 4 5 6 7\n",
        b"1 2 3 4 5 6 7 8 9\n",
        b"18446744073709551615 0 0\n",
        b"0 1 0\n",
    ];
    for case in cases {
        let _ = decode_new(case);
        let _ = decode_input(case);
        let _ = decode_resize(case);
        let _ = decode_pane(case);
        let _ = decode_read(case);
        let _ = decode_attach(case);
        let _ = decode_list(case);
        let _ = decode_output(case);
    }
    let mut many_lines = Vec::new();
    for _ in 0..100 {
        many_lines.extend_from_slice(b"1 80 24 0 1 0 0 0\n");
    }
    assert!(decode_list(&many_lines).is_err());
    let long_header = vec![b'1'; 200];
    let mut payload = long_header;
    payload.push(b'\n');
    assert!(decode_output(&payload).is_err());
}

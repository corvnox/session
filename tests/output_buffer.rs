// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_session::daemon::OutputBuffer;

#[test]
fn output_buffer_wraps_and_tracks_offsets() {
    let mut buffer = OutputBuffer::new(4);
    buffer.append(b"abcdef");
    assert_eq!(buffer.buffered_len(), 4);
    assert_eq!(buffer.base_offset(), 2);
    assert_eq!(buffer.end_offset(), 6);
    let all = buffer.snapshot(0, 16);
    assert_eq!(all.offset, 2);
    assert_eq!(all.next, 6);
    assert_eq!(all.dropped, 2);
    assert_eq!(all.bytes, b"cdef");
    let part = buffer.snapshot(2, 2);
    assert_eq!(part.offset, 2);
    assert_eq!(part.next, 4);
    assert_eq!(part.dropped, 0);
    assert_eq!(part.bytes, b"cd");
    let future = buffer.snapshot(99, 16);
    assert_eq!(future.offset, 6);
    assert_eq!(future.next, 6);
    assert_eq!(future.dropped, 0);
    assert!(future.bytes.is_empty());
}

#[test]
fn output_buffer_minimum_capacity_is_enforced() {
    let mut buffer = OutputBuffer::new(0);
    buffer.append(b"xy");
    assert_eq!(buffer.buffered_len(), 1);
    assert_eq!(buffer.base_offset(), 1);
    assert_eq!(buffer.end_offset(), 2);
    assert_eq!(buffer.snapshot(0, 10).bytes, b"y");
}

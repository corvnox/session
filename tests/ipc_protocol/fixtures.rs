// SPDX-License-Identifier: GPL-3.0-or-later

use std::os::unix::net::UnixStream;
use std::time::Duration;

pub(super) fn pair() -> (UnixStream, UnixStream) {
    let (left, right) = UnixStream::pair().unwrap();
    left.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    right
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    (left, right)
}

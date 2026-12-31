// SPDX-License-Identifier: GPL-3.0-or-later

use super::fixtures::parse;

#[test]
fn rejects_unknown_and_malformed_commands() {
    assert!(parse(&[]).is_err());
    assert!(parse(&["unknown"]).is_err());
    assert!(parse(&["attach"]).is_err());
    assert!(parse(&["attach", "0"]).is_err());
    assert!(parse(&["send", "1"]).is_err());
    assert!(parse(&["resize", "1", "0", "24"]).is_err());
    assert!(parse(&["close"]).is_err());
    assert!(parse(&["list", "extra"]).is_err());
    assert!(parse(&["install-shell", "a", "b"]).is_err());
}

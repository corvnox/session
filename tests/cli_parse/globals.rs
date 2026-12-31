// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use corvnox_session::cli::Command;

use super::fixtures::parse;

#[test]
fn parses_global_overrides_anywhere() {
    let cli = parse(&["list", "--state-dir", "/tmp/state", "--socket", "/tmp/sock"]).unwrap();
    assert_eq!(cli.state_dir, Some(PathBuf::from("/tmp/state")));
    assert_eq!(cli.socket, Some(PathBuf::from("/tmp/sock")));
    assert_eq!(cli.command, Command::List);
    assert!(parse(&["list", "--state-dir"]).is_err());
}

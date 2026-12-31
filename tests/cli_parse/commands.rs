// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use corvnox_session::cli::Command;

use super::fixtures::parse;

#[test]
fn parses_new_with_flags_and_trailing_args() {
    let cli = parse(&[
        "new",
        "--cols",
        "100",
        "--rows",
        "40",
        "--program",
        "/bin/sh",
        "--arg",
        "-l",
        "--",
        "x",
    ])
    .unwrap();
    assert_eq!(
        cli.command,
        Command::New {
            cols: 100,
            rows: 40,
            program: "/bin/sh".into(),
            args: vec!["-l".into(), "x".into()],
        }
    );
    assert!(parse(&["new", "--cols", "0"]).is_err());
    assert!(parse(&["new", "--cols", "1001"]).is_err());
    assert!(parse(&["new", "--bad"]).is_err());
}

#[test]
fn parses_attach_send_resize_close_and_install() {
    let attach = parse(&["attach", "3", "--offset", "12", "--max", "4096", "--follow"]).unwrap();
    assert_eq!(
        attach.command,
        Command::Attach {
            pane: 3,
            offset: 12,
            max: 4096,
            follow: true,
        }
    );
    let send = parse(&["send", "2", "echo", "hi"]).unwrap();
    assert_eq!(
        send.command,
        Command::Send {
            pane: 2,
            text: "echo hi\n".into(),
        }
    );
    let raw = parse(&["send", "2", "abc", "--raw"]).unwrap();
    assert_eq!(
        raw.command,
        Command::Send {
            pane: 2,
            text: "abc".into(),
        }
    );
    assert_eq!(
        parse(&["resize", "1", "80", "24"]).unwrap().command,
        Command::Resize {
            pane: 1,
            cols: 80,
            rows: 24
        }
    );
    assert_eq!(
        parse(&["close", "1"]).unwrap().command,
        Command::Close { pane: 1 }
    );
    assert_eq!(
        parse(&["install-shell", "/tmp/x"]).unwrap().command,
        Command::InstallShell {
            dir: Some(PathBuf::from("/tmp/x")),
        }
    );
}

// SPDX-License-Identifier: GPL-3.0-or-later

use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use corvnox_input::{KeyCode, KeyEvent};
use corvnox_platform::{PtySize, SpawnSpec, UnixBackend};
use corvnox_session::SessionHost;

use super::support::{app_available, key, pump_until, pump_until_exit};

#[test]
fn less_renders_piped_text_and_quits() {
    if !app_available("less") {
        return;
    }
    let spec = SpawnSpec::new("/bin/sh")
        .arg("-c")
        .arg("printf 'alpha-less\\nbeta-less\\n' | less")
        .env("TERM", "xterm-256color")
        .size(PtySize::new(24, 80));
    let mut host = SessionHost::direct(&UnixBackend::new(), spec).expect("host");
    let pane = host.pane_mut();
    pump_until(pane, "alpha-less");
    pane.send_key(&key('q')).expect("q");
    pump_until_exit(pane);
}

#[test]
fn vim_renders_file_and_quits() {
    if !app_available("vim") {
        return;
    }
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let file = std::env::temp_dir().join(format!("corvnox-vim-{}-{stamp}.txt", std::process::id()));
    std::fs::write(&file, "vim-matrix-token\n").expect("write temp file");
    let spec = SpawnSpec::new("vim")
        .arg("-u")
        .arg("NONE")
        .arg("-N")
        .arg("-n")
        .arg("-i")
        .arg("NONE")
        .arg(file.to_string_lossy().into_owned())
        .env("TERM", "xterm-256color")
        .size(PtySize::new(24, 80));
    let mut host = SessionHost::direct(&UnixBackend::new(), spec).expect("host");
    let pane = host.pane_mut();
    pump_until(pane, "vim-matrix-token");
    pane.send_key(&key(':')).expect("colon");
    pane.send_key(&key('q')).expect("q");
    pane.send_key(&key('!')).expect("bang");
    pane.send_key(&KeyEvent::new(KeyCode::Enter, Default::default()))
        .expect("enter");
    pump_until_exit(pane);
    let _ = std::fs::remove_file(&file);
}

#[test]
fn tmux_renders_session_and_exits() {
    if !app_available("tmux") {
        return;
    }
    let socket = format!("corvnox-matrix-{}", std::process::id());
    let spec = SpawnSpec::new("tmux")
        .arg("-L")
        .arg(&socket)
        .arg("-f")
        .arg("/dev/null")
        .arg("new-session")
        .arg("-A")
        .arg("-s")
        .arg("matrix")
        .arg("printf 'tmux-matrix-token\\n'; IFS= read -r _")
        .env("TERM", "xterm-256color")
        .size(PtySize::new(24, 80));
    let mut host = SessionHost::direct(&UnixBackend::new(), spec).expect("host");
    let pane = host.pane_mut();
    pump_until(pane, "tmux-matrix-token");
    pane.send_key(&KeyEvent::new(KeyCode::Enter, Default::default()))
        .expect("enter");
    pump_until_exit(pane);
    let _ = Command::new("tmux")
        .args(["-L", &socket, "kill-server"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

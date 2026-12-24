// SPDX-License-Identifier: GPL-3.0-or-later

use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use corvnox_input::{KeyCode, KeyEvent};
use corvnox_platform::{PtySize, SpawnSpec, UnixBackend};
use corvnox_session::{Pane, SessionHost};

fn app_available(app: &str) -> bool {
    Command::new("sh")
        .arg("-c")
        .arg(format!("command -v {app} >/dev/null 2>&1"))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

fn screen_contains(pane: &Pane, needle: &str) -> bool {
    let rows = pane.screen().size().rows;
    (0..rows).any(|row| pane.screen().row_text(row).contains(needle))
}

fn pump_until(pane: &mut Pane, needle: &str) {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let report = pane.pump().expect("pump");
        if screen_contains(pane, needle) {
            return;
        }
        assert!(
            report.exit.is_none(),
            "app exited before rendering {needle:?}"
        );
        assert!(
            Instant::now() < deadline,
            "timed out waiting for {needle:?}"
        );
        thread::sleep(Duration::from_millis(5));
    }
}

fn pump_until_exit(pane: &mut Pane) {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let report = pane.pump().expect("pump");
        if let Some(exit) = report.exit {
            assert!(exit.success(), "unexpected exit: {exit:?}");
            return;
        }
        assert!(Instant::now() < deadline, "timed out waiting for app exit");
        thread::sleep(Duration::from_millis(5));
    }
}

fn pump_until_exit_any(pane: &mut Pane) {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let report = pane.pump().expect("pump");
        if report.exit.is_some() {
            return;
        }
        assert!(Instant::now() < deadline, "timed out waiting for app exit");
        thread::sleep(Duration::from_millis(5));
    }
}

fn key(ch: char) -> KeyEvent {
    KeyEvent::char(ch, Default::default())
}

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

#[test]
fn htop_renders_and_quits() {
    if !app_available("htop") {
        return;
    }
    let spec = SpawnSpec::new("htop")
        .env("TERM", "xterm-256color")
        .size(PtySize::new(30, 120));
    let mut host = SessionHost::direct(&UnixBackend::new(), spec).expect("host");
    let pane = host.pane_mut();
    pump_until(pane, "CPU");
    pane.send_key(&key('q')).expect("q");
    pump_until_exit(pane);
}

#[test]
fn fzf_renders_choices_and_quits() {
    if !app_available("fzf") {
        return;
    }
    let spec = SpawnSpec::new("/bin/sh")
        .arg("-c")
        .arg("printf 'alpha-fzf\\nbeta-fzf\\n' | fzf --no-mouse")
        .env("TERM", "xterm-256color")
        .size(PtySize::new(24, 80));
    let mut host = SessionHost::direct(&UnixBackend::new(), spec).expect("host");
    let pane = host.pane_mut();
    pump_until(pane, "alpha-fzf");
    pane.send_key(&KeyEvent::new(KeyCode::Escape, Default::default()))
        .expect("escape");
    pump_until_exit_any(pane);
}

#[test]
fn dialog_renders_message_and_accepts_enter() {
    if !app_available("dialog") {
        return;
    }
    let spec = SpawnSpec::new("dialog")
        .args(["--msgbox", "dialog-matrix-token", "10", "40"])
        .env("TERM", "xterm-256color")
        .size(PtySize::new(24, 80));
    let mut host = SessionHost::direct(&UnixBackend::new(), spec).expect("host");
    let pane = host.pane_mut();
    pump_until(pane, "dialog-matrix-token");
    pane.send_key(&KeyEvent::new(KeyCode::Enter, Default::default()))
        .expect("enter");
    pump_until_exit(pane);
}

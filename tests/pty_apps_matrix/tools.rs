// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{KeyCode, KeyEvent};
use corvnox_platform::{PtySize, SpawnSpec, UnixBackend};
use corvnox_session::SessionHost;

use super::support::{app_available, key, pump_until, pump_until_exit, pump_until_exit_any};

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

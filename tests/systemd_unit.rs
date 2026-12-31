// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use corvnox_session::daemon::{SYSTEMD_UNIT_TEMPLATE, install_systemd_unit};

struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("corvnox-unit-{tag}-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn systemd_unit_template_has_service_section() {
    assert!(SYSTEMD_UNIT_TEMPLATE.contains("[Unit]"));
    assert!(SYSTEMD_UNIT_TEMPLATE.contains("[Service]"));
    assert!(SYSTEMD_UNIT_TEMPLATE.contains("ExecStart="));
    assert!(SYSTEMD_UNIT_TEMPLATE.contains("WantedBy=default.target"));
}

#[test]
fn systemd_unit_installs_into_directory() {
    let dir = TempDir::new("install");
    let nested = dir.0.join("systemd").join("user");
    let path = install_systemd_unit(Some(&nested)).unwrap();
    assert_eq!(path, nested.join("corvnox-session.service"));
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        SYSTEMD_UNIT_TEMPLATE
    );
    assert_eq!(install_systemd_unit(Some(&nested)).unwrap(), path);
}

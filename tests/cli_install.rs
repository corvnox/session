// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use corvnox_session::cli::{parse_args, run};

struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("corvnox-cli-{tag}-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn run_args(args: &[&str]) -> Result<String, String> {
    let cli = parse_args(args.iter().map(|arg| (*arg).to_owned()).collect())
        .map_err(|error| error.to_string())?;
    let mut out = Vec::new();
    run(cli, &mut out).map_err(|error| error.to_string())?;
    Ok(String::from_utf8(out).unwrap())
}

#[test]
fn install_shell_is_idempotent_and_bounded() {
    let dir = TempDir::new("shell");
    let dest = dir.0.to_string_lossy().into_owned();
    let first = run_args(&["install-shell", &dest]).unwrap();
    assert!(first.contains("installed"));
    assert!(first.contains("bash.sh"));
    assert!(first.contains("ssh-helper.sh"));
    let content = std::fs::read_to_string(dir.0.join("bash.sh")).unwrap();
    assert!(content.contains("corvnox_progress"));
    let second = run_args(&["install-shell", &dest]).unwrap();
    assert!(second.contains("unchanged"));
    assert!(!second.contains("installed "));
}

#[test]
fn install_terminfo_writes_sources_and_can_compile() {
    let dir = TempDir::new("terminfo");
    let dest = dir.0.to_string_lossy().into_owned();
    let first = run_args(&["install-terminfo", &dest]).unwrap();
    assert!(first.contains("corvnox.ti"));
    assert!(first.contains("xterm-corvnox.ti"));
    assert!(first.contains("tic"));
    assert!(dir.0.join("corvnox.ti").is_file());
    assert!(dir.0.join("xterm-corvnox.ti").is_file());
    let second = run_args(&["install-terminfo", &dest]).unwrap();
    assert!(second.contains("unchanged"));
}

#[test]
fn installers_reject_system_destinations_and_version_prints_protocol() {
    let forbidden = format!("/etc/corvnox-test-{}", std::process::id());
    assert!(run_args(&["install-shell", &forbidden]).is_err());
    assert!(!std::path::Path::new(&forbidden).exists());
    let version = run_args(&["version"]).unwrap();
    assert!(version.contains(env!("CARGO_PKG_VERSION")));
    assert!(version.contains("protocol 1"));
    let help = run_args(&["--help"]).unwrap();
    assert!(help.contains("install-terminfo"));
}

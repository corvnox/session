// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;
use std::process::{Child, Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub(super) struct DaemonProcess {
    pub(super) root: PathBuf,
    child: Option<Child>,
}

impl DaemonProcess {
    pub(super) fn new(tag: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "corvnox-cli-daemon-{tag}-{}-{nanos}",
            std::process::id()
        ));
        std::fs::create_dir_all(&root).unwrap();
        let child = Command::new(env!("CARGO_BIN_EXE_corvnox-session"))
            .arg("--state-dir")
            .arg(&root)
            .arg("daemon")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn daemon binary");
        let mut process = Self {
            root,
            child: Some(child),
        };
        process.wait_ready();
        process
    }

    fn wait_ready(&mut self) {
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline {
            if self.root.join("session.sock").exists() && self.root.join("auth.tokens").exists() {
                return;
            }
            if let Some(child) = self.child.as_mut()
                && let Ok(Some(status)) = child.try_wait()
            {
                panic!("daemon exited early: {status}");
            }
            thread::sleep(Duration::from_millis(10));
        }
        panic!("daemon did not become ready");
    }

    pub(super) fn cli(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_corvnox-session"))
            .arg("--state-dir")
            .arg(&self.root)
            .args(args)
            .output()
            .expect("run cli command")
    }

    pub(super) fn shutdown_and_wait(&mut self) -> std::process::ExitStatus {
        let output = self.cli(&["shutdown"]);
        assert!(
            output.status.success(),
            "shutdown failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let deadline = Instant::now() + Duration::from_secs(5);
        let child = self.child.as_mut().expect("child");
        loop {
            if let Some(status) = child.try_wait().unwrap() {
                self.child = None;
                return status;
            }
            assert!(
                Instant::now() < deadline,
                "daemon did not exit after shutdown"
            );
            thread::sleep(Duration::from_millis(10));
        }
    }
}

impl Drop for DaemonProcess {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

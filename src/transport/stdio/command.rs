// SPDX-License-Identifier: GPL-3.0-or-later

//! Spawning system `ssh` or an arbitrary command over stdio.

use std::process::{Command, Stdio};
use std::sync::Arc;

use corvnox_platform::{PtyError, PtySize};

use super::reader::spawn_reader;
use super::shared::StdioShared;
use super::writer::spawn_writer;

/// Bounded non-PTY stdio transport backed by a child process.
pub struct SshStdio {
    pub(super) shared: Arc<StdioShared>,
}

impl SshStdio {
    /// Spawns `ssh -T host [remote_command]` after validating the host token.
    pub fn ssh(host: &str, remote_command: Option<&str>) -> Result<Self, PtyError> {
        validate_host(host)?;
        let mut args = vec!["-T".to_owned(), host.to_owned()];
        if let Some(command) = remote_command {
            args.push(command.to_owned());
        }
        Self::command("ssh", &args)
    }

    /// Spawns an explicit program with arguments using piped stdio.
    pub fn command(program: &str, args: &[String]) -> Result<Self, PtyError> {
        let mut command = Command::new(program);
        command.args(args);
        Self::from_command(command)
    }

    /// Spawns a pre-configured [`Command`] (args/env configured by the caller).
    pub fn from_command(mut command: Command) -> Result<Self, PtyError> {
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut child = command
            .spawn()
            .map_err(|error| PtyError::io("spawn stdio transport", error))?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| PtyError::io("take stdin", std::io::Error::other("missing stdin")))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| PtyError::io("take stdout", std::io::Error::other("missing stdout")))?;
        let shared = Arc::new(StdioShared::new(child, PtySize::new(24, 80)));
        spawn_writer(Arc::clone(&shared), stdin);
        spawn_reader(Arc::clone(&shared), stdout);
        Ok(Self { shared })
    }
}

fn validate_host(host: &str) -> Result<(), PtyError> {
    if host.is_empty()
        || host.starts_with('-')
        || !host.chars().all(|ch| {
            ch.is_ascii_alphanumeric() || matches!(ch, '@' | '.' | '_' | '-' | ':' | '[' | ']')
        })
    {
        return Err(PtyError::unsupported("invalid ssh host"));
    }
    Ok(())
}

// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane spawning through the local PTY transport.

use corvnox_platform::{PtySize, SpawnSpec, UnixBackend};

use super::super::error::DaemonError;
use super::model::ManagedPane;
use crate::daemon::output::OutputBuffer;
use crate::pane::Pane;
use crate::transport::LocalPty;

#[allow(clippy::too_many_arguments)]
pub(crate) fn spawn_managed(
    program: &str,
    args: &[String],
    cwd: Option<&str>,
    cols: u16,
    rows: u16,
    owner: u64,
    output_limit: usize,
) -> Result<ManagedPane, DaemonError> {
    let size = PtySize::new(rows.max(1), cols.max(1));
    let mut spec = SpawnSpec::new(program)
        .args(args.iter().cloned())
        .size(size);
    if let Some(cwd) = cwd {
        spec = spec.cwd(cwd);
    }
    let term = std::env::var("TERM").unwrap_or_else(|_| "xterm-256color".to_owned());
    spec = spec.env("TERM", term);
    let transport = LocalPty::spawn(&UnixBackend::new(), &spec)?;
    let pane = Pane::new(Box::new(transport), size);
    Ok(ManagedPane {
        pane,
        owner,
        program: program.to_owned(),
        args: args.to_vec(),
        cwd: cwd.map(str::to_owned),
        cols: cols.max(1),
        rows: rows.max(1),
        output: OutputBuffer::new(output_limit),
        alive: true,
    })
}

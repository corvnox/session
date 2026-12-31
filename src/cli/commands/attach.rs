// SPDX-License-Identifier: GPL-3.0-or-later

//! `attach` command: bounded snapshot plus optional event stream.

use std::io::Write;
use std::time::Duration;

use crate::cli::error::CliError;
use crate::ipc::{IpcClient, IpcError};

pub(super) fn run(
    client: &mut IpcClient,
    out: &mut dyn Write,
    pane: u32,
    offset: u64,
    max: usize,
    follow: bool,
) -> Result<(), CliError> {
    let snapshot = client.attach(pane, offset, max, follow)?;
    out.write_all(&snapshot.bytes)?;
    out.flush()?;
    if !follow {
        return Ok(());
    }
    client.set_read_timeout(Some(Duration::from_secs(60)))?;
    loop {
        match client.read_event() {
            Ok(event) => {
                out.write_all(&event.payload)?;
                out.flush()?;
            }
            Err(IpcError::Timeout) => continue,
            Err(_) => break,
        }
    }
    Ok(())
}

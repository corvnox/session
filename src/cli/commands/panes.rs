// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane management CLI commands.

use std::io::Write;

use crate::cli::error::CliError;
use crate::ipc::IpcClient;
use crate::ipc::payload::NewSpec;

pub(super) fn list(client: &mut IpcClient, out: &mut dyn Write) -> Result<(), CliError> {
    for pane in client.list()? {
        writeln!(
            out,
            "id={} cols={} rows={} owner={} alive={} buffered={} base={} end={}",
            pane.id,
            pane.cols,
            pane.rows,
            pane.owner,
            if pane.alive { "yes" } else { "no" },
            pane.buffered,
            pane.base_offset,
            pane.end_offset
        )?;
    }
    Ok(())
}

pub(super) fn new(
    client: &mut IpcClient,
    out: &mut dyn Write,
    cols: u16,
    rows: u16,
    program: &str,
    args: &[String],
) -> Result<(), CliError> {
    let spec = NewSpec {
        cols,
        rows,
        program: program.to_owned(),
        args: args.to_vec(),
    };
    let pane = client.new_pane(&spec)?;
    writeln!(out, "{pane}")?;
    Ok(())
}

pub(super) fn send(client: &mut IpcClient, pane: u32, text: &str) -> Result<(), CliError> {
    client.send_input(pane, text.as_bytes())?;
    Ok(())
}

pub(super) fn resize(
    client: &mut IpcClient,
    pane: u32,
    cols: u16,
    rows: u16,
) -> Result<(), CliError> {
    client.resize(pane, cols, rows)?;
    Ok(())
}

pub(super) fn close(client: &mut IpcClient, pane: u32) -> Result<(), CliError> {
    client.close(pane)?;
    Ok(())
}

pub(super) fn shutdown(client: &mut IpcClient) -> Result<(), CliError> {
    client.shutdown()?;
    Ok(())
}

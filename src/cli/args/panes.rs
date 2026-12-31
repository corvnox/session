// SPDX-License-Identifier: GPL-3.0-or-later

//! `send`, `resize`, `close` and no-argument command parsing.

use super::command::Command;
use super::globals::{parse_u16, parse_u32};
use crate::cli::error::CliError;
use crate::ipc::bounds::MAX_REQUEST_BYTES;

const MAX_SEND_BYTES: usize = MAX_REQUEST_BYTES - 32;

pub(super) fn no_args(args: &[String], command: Command) -> Result<Command, CliError> {
    if args.is_empty() {
        Ok(command)
    } else {
        Err(CliError::Usage("unexpected arguments".into()))
    }
}

pub(super) fn parse_send(args: &[String]) -> Result<Command, CliError> {
    let mut pane = None;
    let mut raw = false;
    let mut parts: Vec<&str> = Vec::new();
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        if arg == "--raw" {
            raw = true;
        } else if arg == "--" {
            parts.extend(args[index + 1..].iter().map(String::as_str));
            break;
        } else if pane.is_none() {
            pane = Some(parse_u32(arg, "pane")?);
        } else {
            parts.push(arg);
        }
        index += 1;
    }
    let pane = pane.ok_or_else(|| CliError::Usage("send requires a pane id".into()))?;
    if parts.is_empty() {
        return Err(CliError::Usage("send requires text".into()));
    }
    let mut text = parts.join(" ");
    if !raw {
        text.push('\n');
    }
    if text.len() > MAX_SEND_BYTES {
        return Err(CliError::Usage("send text too large".into()));
    }
    Ok(Command::Send { pane, text })
}

pub(super) fn parse_resize(args: &[String]) -> Result<Command, CliError> {
    let [pane, cols, rows] = args else {
        return Err(CliError::Usage(
            "resize requires <pane> <cols> <rows>".into(),
        ));
    };
    Ok(Command::Resize {
        pane: parse_u32(pane, "pane")?,
        cols: parse_u16(cols, "cols")?,
        rows: parse_u16(rows, "rows")?,
    })
}

pub(super) fn parse_close(args: &[String]) -> Result<Command, CliError> {
    let [pane] = args else {
        return Err(CliError::Usage("close requires <pane>".into()));
    };
    Ok(Command::Close {
        pane: parse_u32(pane, "pane")?,
    })
}

// SPDX-License-Identifier: GPL-3.0-or-later

//! `attach` command argument parsing.

use super::command::Command;
use super::globals::{parse_u32, parse_u64, parse_usize};
use crate::cli::error::CliError;
use crate::ipc::bounds::MAX_RESPONSE_BYTES;

const DEFAULT_SNAPSHOT_BYTES: usize = 64 * 1024;

pub(super) fn parse(args: &[String]) -> Result<Command, CliError> {
    let mut pane = None;
    let mut offset = 0_u64;
    let mut max = DEFAULT_SNAPSHOT_BYTES;
    let mut follow = false;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        match arg {
            "--offset" => {
                index += 1;
                offset = parse_u64(value(args, index, "--offset")?, "offset")?;
            }
            "--max" => {
                index += 1;
                max = parse_usize(value(args, index, "--max")?, "max", MAX_RESPONSE_BYTES - 64)?;
            }
            "--follow" => follow = true,
            other if other.starts_with('-') => {
                return Err(CliError::Usage(format!("unknown attach option: {other}")));
            }
            other if pane.is_none() => {
                pane = Some(parse_u32(other, "pane")?);
            }
            other => return Err(CliError::Usage(format!("unexpected argument: {other}"))),
        }
        index += 1;
    }
    let pane = pane.ok_or_else(|| CliError::Usage("attach requires a pane id".into()))?;
    Ok(Command::Attach {
        pane,
        offset,
        max,
        follow,
    })
}

fn value<'a>(args: &'a [String], index: usize, flag: &str) -> Result<&'a str, CliError> {
    args.get(index)
        .map(String::as_str)
        .ok_or_else(|| CliError::Usage(format!("{flag} requires a value")))
}

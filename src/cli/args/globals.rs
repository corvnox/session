// SPDX-License-Identifier: GPL-3.0-or-later

//! Global option extraction and scalar argument parsers.

use std::path::PathBuf;

use super::super::error::CliError;

pub(super) struct GlobalOptions {
    pub(super) state_dir: Option<PathBuf>,
    pub(super) socket: Option<PathBuf>,
    pub(super) token: Option<PathBuf>,
    pub(super) rest: Vec<String>,
}

pub(super) fn parse_globals(args: Vec<String>) -> Result<GlobalOptions, CliError> {
    let mut state_dir = None;
    let mut socket = None;
    let mut token = None;
    let mut rest = Vec::new();
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--state-dir" => state_dir = Some(PathBuf::from(next_value(&mut args, "--state-dir")?)),
            "--socket" => socket = Some(PathBuf::from(next_value(&mut args, "--socket")?)),
            "--token" => token = Some(PathBuf::from(next_value(&mut args, "--token")?)),
            _ => rest.push(arg),
        }
    }
    Ok(GlobalOptions {
        state_dir,
        socket,
        token,
        rest,
    })
}

pub(super) fn next_value(
    args: &mut impl Iterator<Item = String>,
    flag: &str,
) -> Result<String, CliError> {
    let value = args
        .next()
        .ok_or_else(|| CliError::Usage(format!("{flag} requires a value")))?;
    if value.is_empty() {
        return Err(CliError::Usage(format!("{flag} value is empty")));
    }
    Ok(value)
}

pub(super) fn parse_u16(token: &str, name: &str) -> Result<u16, CliError> {
    let value = token
        .parse::<u16>()
        .map_err(|_| CliError::Usage(format!("invalid {name}")))?;
    if value == 0 || value > 1000 {
        return Err(CliError::Usage(format!("{name} out of range 1..=1000")));
    }
    Ok(value)
}

pub(super) fn parse_u32(token: &str, name: &str) -> Result<u32, CliError> {
    let value = token
        .parse::<u32>()
        .map_err(|_| CliError::Usage(format!("invalid {name}")))?;
    if value == 0 {
        return Err(CliError::Usage(format!("{name} must be nonzero")));
    }
    Ok(value)
}

pub(super) fn parse_u64(token: &str, name: &str) -> Result<u64, CliError> {
    token
        .parse::<u64>()
        .map_err(|_| CliError::Usage(format!("invalid {name}")))
}

pub(super) fn parse_usize(token: &str, name: &str, max: usize) -> Result<usize, CliError> {
    let value = token
        .parse::<usize>()
        .map_err(|_| CliError::Usage(format!("invalid {name}")))?;
    if value > max {
        return Err(CliError::Usage(format!("{name} exceeds {max}")));
    }
    Ok(value)
}

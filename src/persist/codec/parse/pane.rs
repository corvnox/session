// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane record line parser for persisted state.

use super::super::bounds::{MAX_ARGS, MAX_FIELD_BYTES, MAX_PROGRAM_BYTES};
use super::super::model::PaneRecord;
use crate::percent::decode_token;
use crate::persist::error::PersistError;

pub(super) fn parse_pane(line: &str) -> Result<PaneRecord, PersistError> {
    let fields: Vec<&str> = line.split_whitespace().collect();
    if fields.len() < 8 {
        return Err(PersistError::Corrupt("short pane record".into()));
    }
    if fields[0] != "pane" {
        return Err(PersistError::Corrupt("expected pane record".into()));
    }
    let id = parse_u32(fields[1], "pane id")?;
    let owner = fields[2]
        .parse::<u64>()
        .map_err(|_| PersistError::Corrupt("invalid owner id".into()))?;
    let cols = parse_u16(fields[3], "cols")?;
    let rows = parse_u16(fields[4], "rows")?;
    let program = parse_field(fields[5], MAX_PROGRAM_BYTES)?;
    let argc = fields[6]
        .parse::<usize>()
        .map_err(|_| PersistError::Corrupt("invalid arg count".into()))?;
    if argc > MAX_ARGS || fields.len() != 8 + argc {
        return Err(PersistError::Corrupt("invalid pane field count".into()));
    }
    let mut args = Vec::with_capacity(argc);
    for token in &fields[7..7 + argc] {
        args.push(parse_field(token, MAX_FIELD_BYTES)?);
    }
    let cwd = match fields[7 + argc] {
        "-" => None,
        token => Some(parse_field(token, MAX_FIELD_BYTES)?),
    };
    Ok(PaneRecord {
        id,
        owner,
        cols,
        rows,
        program,
        args,
        cwd,
    })
}

fn parse_field(token: &str, limit: usize) -> Result<String, PersistError> {
    let encoded = token
        .strip_prefix('=')
        .ok_or_else(|| PersistError::Corrupt("invalid encoded field".into()))?;
    decode_token(encoded, limit).map_err(|_| PersistError::Corrupt("invalid field encoding".into()))
}

fn parse_u32(token: &str, name: &str) -> Result<u32, PersistError> {
    token
        .parse::<u32>()
        .map_err(|_| PersistError::Corrupt(format!("invalid {name}")))
}

fn parse_u16(token: &str, name: &str) -> Result<u16, PersistError> {
    token
        .parse::<u16>()
        .map_err(|_| PersistError::Corrupt(format!("invalid {name}")))
}

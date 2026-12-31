// SPDX-License-Identifier: GPL-3.0-or-later

//! New-pane request payload codec.

use super::super::error::IpcError;
use super::fields::{
    MAX_ARGS, MAX_FIELD_BYTES, MAX_PROGRAM_BYTES, decode_field, encode_field, parse_u16,
    parse_usize,
};

/// Requested new pane command and dimensions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewSpec {
    /// Terminal columns (>= 1).
    pub cols: u16,
    /// Terminal rows (>= 1).
    pub rows: u16,
    /// Program path/name.
    pub program: String,
    /// Program arguments.
    pub args: Vec<String>,
}

/// Encodes a validated new-pane request payload.
pub fn encode_new(spec: &NewSpec) -> Result<Vec<u8>, IpcError> {
    if spec.cols == 0
        || spec.rows == 0
        || spec.program.is_empty()
        || spec.program.len() > MAX_PROGRAM_BYTES
        || spec.args.len() > MAX_ARGS
        || spec.args.iter().any(|arg| arg.len() > MAX_FIELD_BYTES)
    {
        return Err(IpcError::Protocol("invalid new-pane request".into()));
    }
    let mut line = format!(
        "{} {} {} {}",
        spec.cols,
        spec.rows,
        encode_field(&spec.program),
        spec.args.len()
    );
    for arg in &spec.args {
        line.push(' ');
        line.push_str(&encode_field(arg));
    }
    Ok(line.into_bytes())
}

/// Decodes a new-pane request payload with field/count bounds.
pub fn decode_new(payload: &[u8]) -> Result<NewSpec, IpcError> {
    let text = std::str::from_utf8(payload)
        .map_err(|_| IpcError::Protocol("new payload not UTF-8".into()))?;
    let fields: Vec<&str> = text.split_whitespace().collect();
    if fields.len() < 4 {
        return Err(IpcError::Protocol("short new payload".into()));
    }
    let cols = parse_u16(fields[0], "cols")?;
    let rows = parse_u16(fields[1], "rows")?;
    let program = decode_field(fields[2], MAX_PROGRAM_BYTES)?;
    let argc = parse_usize(fields[3], "argc")?;
    if cols == 0 || rows == 0 || program.is_empty() || argc > MAX_ARGS || fields.len() != 4 + argc {
        return Err(IpcError::Protocol("invalid new payload".into()));
    }
    let mut args = Vec::with_capacity(argc);
    for token in &fields[4..] {
        args.push(decode_field(token, MAX_FIELD_BYTES)?);
    }
    Ok(NewSpec {
        cols,
        rows,
        program,
        args,
    })
}

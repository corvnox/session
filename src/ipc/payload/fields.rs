// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared payload field encoding and numeric parsing.

use super::super::error::IpcError;
use crate::percent::{decode_token, encode_token};

pub(super) const MAX_PROGRAM_BYTES: usize = 1024;
pub(super) const MAX_FIELD_BYTES: usize = 4096;
pub(super) const MAX_ARGS: usize = 32;

pub(super) fn encode_field(text: &str) -> String {
    format!("={}", encode_token(text.as_bytes()))
}

pub(super) fn decode_field(token: &str, limit: usize) -> Result<String, IpcError> {
    let encoded = token
        .strip_prefix('=')
        .ok_or_else(|| IpcError::Protocol("invalid encoded field".into()))?;
    decode_token(encoded, limit).map_err(|_| IpcError::Protocol("invalid field encoding".into()))
}

pub(super) fn parse_u32(token: &str, name: &str) -> Result<u32, IpcError> {
    token
        .parse::<u32>()
        .map_err(|_| IpcError::Protocol(format!("invalid {name}")))
}

pub(super) fn parse_u64(token: &str, name: &str) -> Result<u64, IpcError> {
    token
        .parse::<u64>()
        .map_err(|_| IpcError::Protocol(format!("invalid {name}")))
}

pub(super) fn parse_u16(token: &str, name: &str) -> Result<u16, IpcError> {
    token
        .parse::<u16>()
        .map_err(|_| IpcError::Protocol(format!("invalid {name}")))
}

pub(super) fn parse_usize(token: &str, name: &str) -> Result<usize, IpcError> {
    token
        .parse::<usize>()
        .map_err(|_| IpcError::Protocol(format!("invalid {name}")))
}

// SPDX-License-Identifier: GPL-3.0-or-later

//! Handshake token and integer field validation.

use super::super::super::bounds::MAX_TOKEN_BYTES;
use super::super::super::error::IpcError;

pub(super) fn parse_u32(token: &str, name: &str) -> Result<u32, IpcError> {
    token
        .parse::<u32>()
        .map_err(|_| IpcError::Protocol(format!("invalid {name}")))
}

pub(super) fn validate_token(token: &str) -> Result<(), IpcError> {
    if token.is_empty()
        || token.len() > MAX_TOKEN_BYTES
        || !token.bytes().all(|byte| byte.is_ascii_graphic())
    {
        return Err(IpcError::Protocol("invalid token format".into()));
    }
    Ok(())
}

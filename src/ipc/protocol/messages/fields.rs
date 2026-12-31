// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared numeric and text field parsing for protocol frames.

use super::super::super::error::IpcError;

pub(super) const MAX_ERROR_MESSAGE_BYTES: usize = 1024;

pub(super) fn parse_u64(token: &str, name: &str) -> Result<u64, IpcError> {
    token
        .parse::<u64>()
        .map_err(|_| IpcError::Protocol(format!("invalid {name}")))
}

pub(super) fn parse_len(token: &str) -> Result<usize, IpcError> {
    token
        .parse::<usize>()
        .map_err(|_| IpcError::Protocol("invalid frame length".into()))
}

pub(super) fn error_text(message: &str) -> String {
    let mut text: String = message
        .chars()
        .filter(|ch| !ch.is_control())
        .take(MAX_ERROR_MESSAGE_BYTES)
        .collect();
    if text.len() > MAX_ERROR_MESSAGE_BYTES {
        text.truncate(MAX_ERROR_MESSAGE_BYTES);
    }
    text
}

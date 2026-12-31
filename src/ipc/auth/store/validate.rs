// SPDX-License-Identifier: GPL-3.0-or-later

//! Token format and uniqueness validation.

use super::super::super::bounds::MAX_TOKEN_BYTES;
use super::super::super::error::IpcError;
use super::super::token::TokenRecord;

pub(super) fn validate_records(records: &[TokenRecord]) -> Result<(), IpcError> {
    if records.is_empty() || records.len() > 32 {
        return Err(IpcError::Protocol("invalid auth record count".into()));
    }
    for (index, record) in records.iter().enumerate() {
        validate_token(&record.token)?;
        if records[..index]
            .iter()
            .any(|previous| previous.token == record.token)
        {
            return Err(IpcError::Protocol("duplicate auth token".into()));
        }
    }
    Ok(())
}

pub(super) fn validate_token(token: &str) -> Result<(), IpcError> {
    if token.is_empty()
        || token.len() > MAX_TOKEN_BYTES
        || !token.bytes().all(|byte| byte.is_ascii_hexdigit())
    {
        return Err(IpcError::Protocol("invalid auth token format".into()));
    }
    Ok(())
}

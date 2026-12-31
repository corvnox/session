// SPDX-License-Identifier: GPL-3.0-or-later

//! Auth file encode/decode helpers.

use super::super::super::capability::Capability;
use super::super::super::error::IpcError;
use super::super::token::{TokenRecord, TokenStore};
use super::validate::validate_token;

pub(super) fn serialize_auth(records: &[TokenRecord], header: &str) -> String {
    let mut out = String::from(header);
    out.push('\n');
    for record in records {
        out.push_str(&format!(
            "{} {} {}\n",
            record.capability.as_str(),
            record.owner,
            record.token
        ));
    }
    out
}

pub(super) fn parse_auth(
    text: &str,
    header: &str,
    max_records: usize,
) -> Result<TokenStore, IpcError> {
    let mut lines = text.lines();
    if lines.next() != Some(header) {
        return Err(IpcError::Protocol("invalid auth header".into()));
    }
    let mut records = Vec::new();
    for line in lines {
        if records.len() >= max_records {
            return Err(IpcError::TooLarge { limit: max_records });
        }
        records.push(parse_record(line)?);
    }
    super::validate::validate_records(&records)?;
    Ok(TokenStore::new(records))
}

fn parse_record(line: &str) -> Result<TokenRecord, IpcError> {
    let fields: Vec<&str> = line.split_whitespace().collect();
    let [capability, owner, token] = fields.as_slice() else {
        return Err(IpcError::Protocol("malformed auth record".into()));
    };
    let capability = Capability::parse(capability)
        .ok_or_else(|| IpcError::Protocol("invalid auth capability".into()))?;
    let owner = owner
        .parse::<u64>()
        .map_err(|_| IpcError::Protocol("invalid auth owner".into()))?;
    validate_token(token)?;
    Ok(TokenRecord {
        capability,
        owner,
        token: (*token).to_owned(),
    })
}

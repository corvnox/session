// SPDX-License-Identifier: GPL-3.0-or-later

//! Auth token store generation, load and save.

use std::path::Path;

use super::super::super::error::IpcError;
use super::super::random::random_token;
use super::super::token::{TokenRecord, TokenStore};
use crate::persist::secure;

const AUTH_VERSION: &str = "corvnox-auth 1";
const MAX_AUTH_BYTES: usize = 4096;
const MAX_RECORDS: usize = 16;

impl TokenStore {
    /// Generates a fresh store with control, own-pane and read-only tokens.
    pub fn generate() -> Result<Self, IpcError> {
        let records = vec![
            TokenRecord {
                capability: super::super::super::Capability::Control,
                owner: 0,
                token: random_token()?,
            },
            TokenRecord {
                capability: super::super::super::Capability::OwnPane,
                owner: 1,
                token: random_token()?,
            },
            TokenRecord {
                capability: super::super::super::Capability::ReadOnly,
                owner: 2,
                token: random_token()?,
            },
        ];
        Ok(Self::new(records))
    }

    /// Loads an existing auth file or atomically creates one with mode `0600`.
    pub fn load_or_create(path: &Path) -> Result<Self, IpcError> {
        if path.exists() {
            return Self::load(path);
        }
        let store = Self::generate()?;
        store.save(path)?;
        Ok(store)
    }

    /// Saves the store atomically with mode `0600`.
    pub fn save(&self, path: &Path) -> Result<(), IpcError> {
        super::validate::validate_records(self.records())?;
        let text = super::codec::serialize_auth(self.records(), AUTH_VERSION);
        secure::write_atomic(path, text.as_bytes(), 0o600).map_err(IpcError::Io)
    }

    /// Loads and validates an auth file bounded to 4 KiB.
    pub fn load(path: &Path) -> Result<Self, IpcError> {
        let bytes = secure::read_bounded(path, MAX_AUTH_BYTES).map_err(|error| match error {
            crate::persist::PersistError::TooLarge { limit } => IpcError::TooLarge { limit },
            crate::persist::PersistError::Io(error) => IpcError::Io(error),
            other => IpcError::Protocol(other.to_string()),
        })?;
        let text = String::from_utf8(bytes)
            .map_err(|_| IpcError::Protocol("auth file is not UTF-8".into()))?;
        super::codec::parse_auth(&text, AUTH_VERSION, MAX_RECORDS)
    }
}

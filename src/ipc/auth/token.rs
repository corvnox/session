// SPDX-License-Identifier: GPL-3.0-or-later

//! Token records and authentication lookup.

use super::super::access::ClientIdentity;
use super::super::capability::Capability;

/// One stored credential linked to a capability ceiling and owner id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TokenRecord {
    /// Maximum capability this token can request.
    pub capability: Capability,
    /// Owner identity assigned to panes created with this token.
    pub owner: u64,
    /// Secret token string (never logged).
    pub token: String,
}

/// In-memory auth token set loaded from or saved to a `0600` file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TokenStore {
    records: Vec<TokenRecord>,
}

impl TokenStore {
    /// Builds a store from explicit records (tokens unique).
    #[must_use]
    pub fn new(records: Vec<TokenRecord>) -> Self {
        Self { records }
    }

    /// Returns stored records.
    #[must_use]
    pub fn records(&self) -> &[TokenRecord] {
        &self.records
    }

    /// Returns the token paired with `capability`, if present.
    #[must_use]
    pub fn token_for(&self, capability: Capability) -> Option<&str> {
        self.records
            .iter()
            .find(|record| record.capability == capability)
            .map(|record| record.token.as_str())
    }

    /// Authenticates a token and clamps the requested capability to its ceiling.
    #[must_use]
    pub fn authenticate(&self, token: &str, requested: Capability) -> Option<ClientIdentity> {
        let match_record = self
            .records
            .iter()
            .find(|record| constant_time_eq(record.token.as_bytes(), token.as_bytes()))?;
        Some(ClientIdentity {
            capability: match_record.capability.grant(requested),
            owner: match_record.owner,
        })
    }
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut diff = 0_u8;
    for (a, b) in left.iter().zip(right) {
        diff |= a ^ b;
    }
    diff == 0
}

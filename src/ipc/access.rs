// SPDX-License-Identifier: GPL-3.0-or-later

//! Authenticated client identity and capability enforcement.

use super::capability::Capability;
use super::error_code::ErrorCode;
use super::operation::Operation;

/// Identity bound to an authenticated connection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClientIdentity {
    /// Granted capability ceiling.
    pub capability: Capability,
    /// Owner id assigned to panes created by this identity.
    pub owner: u64,
}

/// Authorizes an operation against a pane owner without silent escalation.
pub fn authorize(
    identity: ClientIdentity,
    operation: Operation,
    pane_owner: Option<u64>,
) -> Result<(), ErrorCode> {
    let owns = pane_owner.is_some_and(|owner| owner == identity.owner);
    if identity.capability.allows(operation, owns) {
        Ok(())
    } else {
        Err(ErrorCode::Forbidden)
    }
}

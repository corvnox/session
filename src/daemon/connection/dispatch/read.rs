// SPDX-License-Identifier: GPL-3.0-or-later

//! Read operation dispatch.

use super::super::super::context::{ConnectionContext, lock_state};
use super::outcome::{Outcome, error, ok, pane_owner};
use crate::ipc::ClientIdentity;
use crate::ipc::error_code::ErrorCode;
use crate::ipc::operation::Operation;
use crate::ipc::payload::{decode_read, encode_output};

pub(super) fn read(
    id: u64,
    payload: &[u8],
    identity: ClientIdentity,
    context: &ConnectionContext,
) -> Outcome {
    let spec = match decode_read(payload) {
        Ok(spec) => spec,
        Err(_) => return error(id, ErrorCode::BadRequest),
    };
    if let Err(outcome) = pane_owner(context, id, identity, Operation::Read, spec.pane) {
        return outcome;
    }
    let chunk = {
        let state = lock_state(&context.state);
        match state.snapshot(spec.pane, spec.offset, spec.max) {
            Ok(chunk) => chunk,
            Err(code) => return error(id, code),
        }
    };
    ok(id, encode_output(&chunk))
}

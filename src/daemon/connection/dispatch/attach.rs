// SPDX-License-Identifier: GPL-3.0-or-later

//! Attach operation dispatch with optional follow streaming.

use super::super::super::context::{ConnectionContext, lock_state};
use super::outcome::{Outcome, error, pane_owner};
use crate::ipc::ClientIdentity;
use crate::ipc::error_code::ErrorCode;
use crate::ipc::operation::Operation;
use crate::ipc::payload::{decode_attach, encode_output};
use crate::ipc::protocol::ResponseFrame;

pub(super) fn attach(
    id: u64,
    payload: &[u8],
    identity: ClientIdentity,
    context: &ConnectionContext,
) -> Outcome {
    let spec = match decode_attach(payload) {
        Ok(spec) => spec,
        Err(_) => return error(id, ErrorCode::BadRequest),
    };
    if let Err(outcome) = pane_owner(context, id, identity, Operation::Attach, spec.pane) {
        return outcome;
    }
    let chunk = {
        let state = lock_state(&context.state);
        match state.snapshot(spec.pane, spec.offset, spec.max) {
            Ok(chunk) => chunk,
            Err(code) => return error(id, code),
        }
    };
    let response = ResponseFrame::Ok {
        id,
        payload: encode_output(&chunk),
    };
    if spec.follow {
        Outcome::Follow {
            response,
            pane: spec.pane,
            offset: chunk.next,
        }
    } else {
        Outcome::Reply(response)
    }
}

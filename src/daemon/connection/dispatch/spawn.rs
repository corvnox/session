// SPDX-License-Identifier: GPL-3.0-or-later

//! New pane and shutdown operation dispatch.

use std::sync::atomic::Ordering;

use super::super::super::context::{ConnectionContext, lock_state};
use super::outcome::{Outcome, deny, error, ok};
use crate::ipc::error_code::ErrorCode;
use crate::ipc::operation::Operation;
use crate::ipc::payload::decode_new;
use crate::ipc::{ClientIdentity, authorize};

pub(super) fn new_pane(
    id: u64,
    payload: &[u8],
    identity: ClientIdentity,
    context: &ConnectionContext,
) -> Outcome {
    if authorize(identity, Operation::New, None).is_err() {
        return deny(context, id, identity, Operation::New);
    }
    let spec = match decode_new(payload) {
        Ok(spec) => spec,
        Err(_) => return error(id, ErrorCode::BadRequest),
    };
    let result = {
        let mut state = lock_state(&context.state);
        match state.create_pane(spec, identity.owner) {
            Ok(pane) => state
                .save_to(&context.paths)
                .map(|()| pane)
                .map_err(|_| ErrorCode::Internal),
            Err(code) => Err(code),
        }
    };
    match result {
        Ok(pane) => ok(id, pane.to_string().into_bytes()),
        Err(code) => error(id, code),
    }
}

pub(super) fn shutdown(id: u64, identity: ClientIdentity, context: &ConnectionContext) -> Outcome {
    if authorize(identity, Operation::Shutdown, None).is_err() {
        return deny(context, id, identity, Operation::Shutdown);
    }
    context.stop.store(true, Ordering::SeqCst);
    ok(id, Vec::new())
}

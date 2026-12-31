// SPDX-License-Identifier: GPL-3.0-or-later

//! Mutating pane operations: input, resize and close.

use super::super::super::context::{ConnectionContext, lock_state};
use super::outcome::{Outcome, error, ok, pane_owner};
use crate::ipc::ClientIdentity;
use crate::ipc::error_code::ErrorCode;
use crate::ipc::operation::Operation;
use crate::ipc::payload::{decode_input, decode_pane, decode_resize};

pub(super) fn input(
    id: u64,
    payload: &[u8],
    identity: ClientIdentity,
    context: &ConnectionContext,
) -> Outcome {
    let (pane, bytes) = match decode_input(payload) {
        Ok(parsed) => parsed,
        Err(_) => return error(id, ErrorCode::BadRequest),
    };
    if let Err(outcome) = pane_owner(context, id, identity, Operation::Input, pane) {
        return outcome;
    }
    let result = {
        let mut state = lock_state(&context.state);
        state.write_input(pane, bytes)
    };
    match result {
        Ok(()) => ok(id, Vec::new()),
        Err(code) => error(id, code),
    }
}

pub(super) fn resize(
    id: u64,
    payload: &[u8],
    identity: ClientIdentity,
    context: &ConnectionContext,
) -> Outcome {
    let (pane, cols, rows) = match decode_resize(payload) {
        Ok(parsed) => parsed,
        Err(_) => return error(id, ErrorCode::BadRequest),
    };
    if let Err(outcome) = pane_owner(context, id, identity, Operation::Resize, pane) {
        return outcome;
    }
    let result = {
        let mut state = lock_state(&context.state);
        match state.resize(pane, cols, rows) {
            Ok(()) => state
                .save_to(&context.paths)
                .map_err(|_| ErrorCode::Internal),
            Err(code) => Err(code),
        }
    };
    match result {
        Ok(()) => ok(id, Vec::new()),
        Err(code) => error(id, code),
    }
}

pub(super) fn close(
    id: u64,
    payload: &[u8],
    identity: ClientIdentity,
    context: &ConnectionContext,
) -> Outcome {
    let pane = match decode_pane(payload) {
        Ok(pane) => pane,
        Err(_) => return error(id, ErrorCode::BadRequest),
    };
    if let Err(outcome) = pane_owner(context, id, identity, Operation::Close, pane) {
        return outcome;
    }
    let result = {
        let mut state = lock_state(&context.state);
        match state.close_pane(pane) {
            Ok(()) => state
                .save_to(&context.paths)
                .map_err(|_| ErrorCode::Internal),
            Err(code) => Err(code),
        }
    };
    match result {
        Ok(()) => ok(id, Vec::new()),
        Err(code) => error(id, code),
    }
}

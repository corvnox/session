// SPDX-License-Identifier: GPL-3.0-or-later

//! Dispatch outcomes, error mapping and audit-on-deny helpers.

use super::super::super::context::{ConnectionContext, lock_state};
use crate::ipc::error_code::ErrorCode;
use crate::ipc::operation::Operation;
use crate::ipc::protocol::ResponseFrame;
use crate::ipc::{ClientIdentity, authorize};

pub enum Outcome {
    Reply(ResponseFrame),
    Follow {
        response: ResponseFrame,
        pane: u32,
        offset: u64,
    },
}

pub(super) fn ok(id: u64, payload: Vec<u8>) -> Outcome {
    Outcome::Reply(ResponseFrame::Ok { id, payload })
}

pub(super) fn error(id: u64, code: ErrorCode) -> Outcome {
    Outcome::Reply(ResponseFrame::Err {
        id,
        code,
        message: code_message(code).to_owned(),
    })
}

pub(super) fn deny(
    context: &ConnectionContext,
    id: u64,
    identity: ClientIdentity,
    operation: Operation,
) -> Outcome {
    context.audit.record(format!(
        "deny op={} cap={}",
        operation.as_str(),
        identity.capability.as_str()
    ));
    error(id, ErrorCode::Forbidden)
}

pub(super) fn pane_owner(
    context: &ConnectionContext,
    id: u64,
    identity: ClientIdentity,
    operation: Operation,
    pane: u32,
) -> Result<u64, Outcome> {
    let owner = {
        let state = lock_state(&context.state);
        state.owner_of(pane)
    };
    let Some(owner) = owner else {
        return Err(error(id, ErrorCode::NotFound));
    };
    if authorize(identity, operation, Some(owner)).is_err() {
        return Err(deny(context, id, identity, operation));
    }
    Ok(owner)
}

pub(super) fn code_message(code: ErrorCode) -> &'static str {
    match code {
        ErrorCode::BadRequest => "bad request",
        ErrorCode::Unauthorized => "unauthorized",
        ErrorCode::Forbidden => "forbidden",
        ErrorCode::NotFound => "pane not found",
        ErrorCode::TooLarge => "payload too large",
        ErrorCode::Backpressure => "pane input backpressure",
        ErrorCode::Version => "unsupported protocol version",
        ErrorCode::Internal => "internal error",
    }
}

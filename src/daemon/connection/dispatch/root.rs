// SPDX-License-Identifier: GPL-3.0-or-later

//! Root request dispatch by operation.

use super::super::super::context::{ConnectionContext, lock_state};
use super::attach;
use super::mutate;
use super::outcome::{Outcome, deny, ok};
use super::read;
use super::spawn;
use crate::ipc::operation::Operation;
use crate::ipc::payload::encode_list;
use crate::ipc::protocol::RequestFrame;
use crate::ipc::{ClientIdentity, authorize};

pub fn dispatch(
    request: RequestFrame,
    identity: ClientIdentity,
    context: &ConnectionContext,
) -> Outcome {
    let id = request.id;
    let payload = request.payload;
    match request.operation {
        Operation::List => {
            if authorize(identity, Operation::List, None).is_err() {
                return deny(context, id, identity, Operation::List);
            }
            let state = lock_state(&context.state);
            ok(id, encode_list(&state.list()))
        }
        Operation::Read => read::read(id, &payload, identity, context),
        Operation::Attach => attach::attach(id, &payload, identity, context),
        Operation::Input => mutate::input(id, &payload, identity, context),
        Operation::Resize => mutate::resize(id, &payload, identity, context),
        Operation::Close => mutate::close(id, &payload, identity, context),
        Operation::New => spawn::new_pane(id, &payload, identity, context),
        Operation::Shutdown => spawn::shutdown(id, identity, context),
    }
}

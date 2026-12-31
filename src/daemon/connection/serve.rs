// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-connection request loop with bounded timeouts.

use std::os::unix::net::UnixStream;
use std::sync::atomic::Ordering;

use super::super::context::ConnectionContext;
use super::attach;
use super::dispatch::{Outcome, dispatch};
use super::handshake;
use crate::ipc::bounds::CONNECTION_TIMEOUT;
use crate::ipc::framing::ProtocolStream;
use crate::ipc::protocol::{read_request, write_response};

pub fn serve(stream: UnixStream, context: &ConnectionContext) {
    let _ = stream.set_read_timeout(Some(CONNECTION_TIMEOUT));
    let _ = stream.set_write_timeout(Some(CONNECTION_TIMEOUT));
    let mut io = ProtocolStream::new(stream);
    let Ok(identity) = handshake::authenticate(&mut io, context) else {
        return;
    };
    while !context.stop.load(Ordering::Relaxed) {
        let request = match read_request(&mut io) {
            Ok(request) => request,
            Err(_) => break,
        };
        match dispatch(request, identity, context) {
            Outcome::Reply(response) => {
                if write_response(&mut io, &response).is_err() {
                    break;
                }
            }
            Outcome::Follow {
                response,
                pane,
                offset,
            } => {
                if write_response(&mut io, &response).is_err() {
                    break;
                }
                attach::follow(&mut io, pane, offset, context);
                break;
            }
        }
    }
}

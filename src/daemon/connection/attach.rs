// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded output streaming for attached follow connections.

use std::io::{Read, Write};
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;

use super::super::context::{ConnectionContext, lock_state};
use crate::ipc::bounds::MAX_EVENT_BYTES;
use crate::ipc::framing::ProtocolStream;
use crate::ipc::protocol::{EventFrame, write_event};

pub(super) fn follow<S: Read + Write>(
    io: &mut ProtocolStream<S>,
    pane: u32,
    mut offset: u64,
    context: &ConnectionContext,
) {
    while !context.stop.load(Ordering::Relaxed) {
        let chunk = {
            let state = lock_state(&context.state);
            match state.snapshot(pane, offset, MAX_EVENT_BYTES) {
                Ok(chunk) => chunk,
                Err(_) => break,
            }
        };
        offset = chunk.next;
        if chunk.bytes.is_empty() {
            thread::sleep(context.poll_interval.min(Duration::from_millis(20)));
            continue;
        }
        let event = EventFrame {
            pane,
            offset: chunk.offset,
            payload: chunk.bytes,
        };
        if write_event(io, &event).is_err() {
            break;
        }
    }
}

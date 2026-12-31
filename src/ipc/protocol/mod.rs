// SPDX-License-Identifier: GPL-3.0-or-later

//! Versioned handshake and message framing for the local IPC protocol.

mod handshake;
mod messages;

pub use handshake::{
    Hello, Welcome, read_deny, read_handshake, read_hello, read_welcome, write_deny, write_hello,
    write_welcome,
};
pub use messages::{
    EventFrame, RequestFrame, ResponseFrame, read_event, read_request, read_response, write_event,
    write_request, write_response,
};

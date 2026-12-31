// SPDX-License-Identifier: GPL-3.0-or-later

//! Client connection handler: handshake, request loop and streaming attach.

mod attach;
mod dispatch;
mod handshake;
mod serve;

pub(super) use serve::serve;

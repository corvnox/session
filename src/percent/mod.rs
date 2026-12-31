// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded percent-encoding used by OSC payloads, layout and IPC fields.

mod decode;
mod encode;
mod error;

pub use decode::decode_token;
pub use encode::{encode_path, encode_token};
pub use error::DecodeError;

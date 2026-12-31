// SPDX-License-Identifier: GPL-3.0-or-later

//! Protocol version, framing bounds and timeouts.

use std::time::Duration;

/// IPC protocol version exchanged in the handshake.
pub const PROTOCOL_VERSION: u32 = 1;
/// Maximum request payload bytes.
pub const MAX_REQUEST_BYTES: usize = 256 * 1024;
/// Maximum response payload bytes.
pub const MAX_RESPONSE_BYTES: usize = 512 * 1024;
/// Maximum streamed event payload bytes.
pub const MAX_EVENT_BYTES: usize = 64 * 1024;
/// Maximum line header bytes including the newline.
pub const MAX_LINE_BYTES: usize = 256;
/// Maximum auth token length.
pub const MAX_TOKEN_BYTES: usize = 128;
/// Socket read/write timeout for handshake and non-streaming requests.
pub const CONNECTION_TIMEOUT: Duration = Duration::from_secs(5);

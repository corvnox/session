// SPDX-License-Identifier: GPL-3.0-or-later

//! Versioned local IPC protocol, auth, capabilities and streaming framing.

pub(crate) mod access;
pub(crate) mod audit;
pub mod auth;
pub(crate) mod bounds;
pub(crate) mod capability;
#[cfg(unix)]
mod client;
pub(crate) mod error;
pub(crate) mod error_code;
pub(crate) mod framing;
pub(crate) mod operation;
pub mod payload;
pub mod protocol;

pub use access::{ClientIdentity, authorize};
pub use audit::AuditLog;
pub use bounds::{
    CONNECTION_TIMEOUT, MAX_EVENT_BYTES, MAX_LINE_BYTES, MAX_REQUEST_BYTES, MAX_RESPONSE_BYTES,
    MAX_TOKEN_BYTES, PROTOCOL_VERSION,
};
pub use capability::Capability;
#[cfg(unix)]
pub use client::IpcClient;
pub use error::IpcError;
pub use error_code::ErrorCode;
pub use framing::ProtocolStream;
pub use operation::Operation;

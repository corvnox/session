// SPDX-License-Identifier: GPL-3.0-or-later

//! Stable machine-readable IPC error codes.

use std::fmt;

/// Error code sent in error responses and audits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ErrorCode {
    /// Malformed frame or payload.
    BadRequest,
    /// Missing/invalid token or version mismatch.
    Unauthorized,
    /// Capability or pane ownership denied the operation.
    Forbidden,
    /// Pane identifier does not exist.
    NotFound,
    /// Payload exceeds a protocol bound.
    TooLarge,
    /// Input or output queue applied backpressure.
    Backpressure,
    /// Unsupported protocol version.
    Version,
    /// Internal daemon failure.
    Internal,
}

impl ErrorCode {
    /// Wire representation used in response headers.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::BadRequest => "bad_request",
            Self::Unauthorized => "unauthorized",
            Self::Forbidden => "forbidden",
            Self::NotFound => "not_found",
            Self::TooLarge => "too_large",
            Self::Backpressure => "backpressure",
            Self::Version => "version",
            Self::Internal => "internal",
        }
    }

    /// Parses a wire error code.
    #[must_use]
    pub fn parse(token: &str) -> Option<Self> {
        match token {
            "bad_request" => Some(Self::BadRequest),
            "unauthorized" => Some(Self::Unauthorized),
            "forbidden" => Some(Self::Forbidden),
            "not_found" => Some(Self::NotFound),
            "too_large" => Some(Self::TooLarge),
            "backpressure" => Some(Self::Backpressure),
            "version" => Some(Self::Version),
            "internal" => Some(Self::Internal),
            _ => None,
        }
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

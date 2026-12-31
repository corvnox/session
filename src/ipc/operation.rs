// SPDX-License-Identifier: GPL-3.0-or-later

//! Versioned IPC operations.

/// Operations accepted after authentication.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Operation {
    /// List panes and metadata (read-only).
    List,
    /// Read buffered pane output (read-only).
    Read,
    /// Write input bytes to a pane.
    Input,
    /// Resize a pane.
    Resize,
    /// Spawn a new pane owned by the requesting identity.
    New,
    /// Close a pane.
    Close,
    /// Attach to a pane: bounded snapshot and optional stream.
    Attach,
    /// Gracefully stop the daemon (control only).
    Shutdown,
}

impl Operation {
    /// Stable lower-case wire name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::List => "list",
            Self::Read => "read",
            Self::Input => "input",
            Self::Resize => "resize",
            Self::New => "new",
            Self::Close => "close",
            Self::Attach => "attach",
            Self::Shutdown => "shutdown",
        }
    }

    /// Parses a wire operation name.
    #[must_use]
    pub fn parse(token: &str) -> Option<Self> {
        match token {
            "list" => Some(Self::List),
            "read" => Some(Self::Read),
            "input" => Some(Self::Input),
            "resize" => Some(Self::Resize),
            "new" => Some(Self::New),
            "close" => Some(Self::Close),
            "attach" => Some(Self::Attach),
            "shutdown" => Some(Self::Shutdown),
            _ => None,
        }
    }
}

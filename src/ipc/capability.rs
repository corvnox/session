// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-client capabilities and operation authorization matrix.

use super::operation::Operation;

/// Capability ceiling granted to an authenticated client.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Capability {
    /// List/read/attach any pane; never mutate or spawn.
    ReadOnly = 0,
    /// Read/attach/control only panes owned by the token identity; may spawn.
    OwnPane = 1,
    /// Full control over every pane, including shutdown.
    Control = 2,
}

impl Capability {
    /// Stable wire name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ReadOnly => "read-only",
            Self::OwnPane => "own-pane",
            Self::Control => "control",
        }
    }

    /// Parses a wire capability name.
    #[must_use]
    pub fn parse(token: &str) -> Option<Self> {
        match token {
            "read-only" => Some(Self::ReadOnly),
            "own-pane" => Some(Self::OwnPane),
            "control" => Some(Self::Control),
            _ => None,
        }
    }

    /// Clamps a requested capability to this token's ceiling.
    #[must_use]
    pub fn grant(self, requested: Self) -> Self {
        if requested <= self { requested } else { self }
    }

    /// Checks whether this capability permits `operation` on a pane.
    ///
    /// `owns` is true when the pane's owner id matches the client identity.
    #[must_use]
    pub fn allows(self, operation: Operation, owns: bool) -> bool {
        match operation {
            Operation::List => true,
            Operation::Read | Operation::Attach => {
                matches!(self, Self::ReadOnly | Self::Control) || (self == Self::OwnPane && owns)
            }
            Operation::Input | Operation::Resize | Operation::Close => {
                self == Self::Control || (self == Self::OwnPane && owns)
            }
            Operation::New => matches!(self, Self::OwnPane | Self::Control),
            Operation::Shutdown => self == Self::Control,
        }
    }
}

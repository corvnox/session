// SPDX-License-Identifier: GPL-3.0-or-later

//! Transport trait and kind marker.

use corvnox_platform::PtyHandle;

/// Logical transport backend kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TransportKind {
    /// Local platform PTY.
    LocalPty,
    /// System `ssh` or arbitrary command attached over stdio.
    SshStdio,
    /// In-memory fake transport for tests.
    Memory,
}

/// Byte-stream transport accepted by panes; every transport is a `PtyHandle`.
pub trait Transport: PtyHandle {
    /// Returns the transport backend kind.
    fn kind(&self) -> TransportKind;
}

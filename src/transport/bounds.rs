// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared transport buffer bounds.

/// Maximum buffered output for the SSH stdio transport (1 MiB).
pub const MAX_SSH_BUFFER_BYTES: usize = 1024 * 1024;
/// Maximum queued input for the SSH stdio transport (256 KiB).
pub const MAX_STDIO_WRITE_BYTES: usize = 256 * 1024;
/// Default output/write bound for the in-memory fake transport (1 MiB).
pub const MAX_MEMORY_BUFFER_BYTES: usize = 1024 * 1024;

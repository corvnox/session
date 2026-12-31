// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounds for persisted session state.

/// State format version.
pub const STATE_VERSION: u32 = 1;
/// Maximum serialized state size.
pub const MAX_STATE_BYTES: usize = 256 * 1024;
/// Maximum arguments kept per persisted pane.
pub const MAX_ARGS: usize = 32;
/// Maximum encoded program bytes.
pub const MAX_PROGRAM_BYTES: usize = 1024;
/// Maximum encoded argument or cwd bytes.
pub const MAX_FIELD_BYTES: usize = 4096;
/// Maximum pane records in a state file.
pub const MAX_RECORDS: usize = 64;

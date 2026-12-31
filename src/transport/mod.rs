// SPDX-License-Identifier: GPL-3.0-or-later

//! Transport abstraction: local PTY, SSH stdio base and in-memory fake.

mod bounds;
mod local;
mod memory;
mod stdio;
mod trait_def;

pub use bounds::{MAX_MEMORY_BUFFER_BYTES, MAX_SSH_BUFFER_BYTES, MAX_STDIO_WRITE_BYTES};
pub use local::LocalPty;
pub use memory::MemoryTransport;
pub use stdio::SshStdio;
pub use trait_def::{Transport, TransportKind};

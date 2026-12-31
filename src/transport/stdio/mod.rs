// SPDX-License-Identifier: GPL-3.0-or-later

//! SSH/system-command stdio transport with bounded buffers and worker threads.

mod command;
mod drop;
mod handle;
mod handle_lifecycle;
mod reader;
mod shared;
mod writer;

pub use command::SshStdio;

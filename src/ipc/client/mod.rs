// SPDX-License-Identifier: GPL-3.0-or-later

//! Unix local-socket IPC client.

mod connect;
mod ops;

pub use connect::IpcClient;

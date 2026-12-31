// SPDX-License-Identifier: GPL-3.0-or-later

//! CLI target path resolution and control-token loading.

use std::path::{Path, PathBuf};

use super::super::ipc::auth::TokenStore;
use super::super::ipc::{Capability, ErrorCode, IpcError};
use super::super::persist::SessionPaths;
use super::args::Cli;
use super::error::CliError;

/// Resolved state directory, socket path and token file.
pub struct TargetPaths {
    /// IPC socket path.
    pub socket: PathBuf,
    /// Auth token file path.
    pub token: PathBuf,
}

/// Resolves CLI overrides over XDG state defaults.
pub fn resolve(cli: &Cli) -> Result<TargetPaths, CliError> {
    let state = match &cli.state_dir {
        Some(dir) => SessionPaths::with_root(dir),
        None => SessionPaths::from_env()?,
    };
    let socket = cli.socket.clone().unwrap_or_else(|| state.socket_file());
    let token = cli.token.clone().unwrap_or_else(|| state.auth_file());
    Ok(TargetPaths { socket, token })
}

/// Loads the control token from an auth file without logging secrets.
pub fn load_control_token(path: &Path) -> Result<String, CliError> {
    let store = TokenStore::load(path)?;
    store
        .token_for(Capability::Control)
        .map(str::to_owned)
        .ok_or_else(|| {
            CliError::Ipc(IpcError::Denied {
                code: ErrorCode::Unauthorized,
                message: "control token missing".into(),
            })
        })
}

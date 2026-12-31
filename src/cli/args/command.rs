// SPDX-License-Identifier: GPL-3.0-or-later

//! CLI command and global option structures.

use std::path::PathBuf;

/// Parsed command line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cli {
    /// Override for the XDG state directory.
    pub state_dir: Option<PathBuf>,
    /// Override for the IPC socket path.
    pub socket: Option<PathBuf>,
    /// Override for the auth token file path.
    pub token: Option<PathBuf>,
    /// Selected command.
    pub command: Command,
}

/// Supported CLI commands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    /// Run the background session daemon.
    Daemon,
    /// List panes.
    List,
    /// Spawn a new pane.
    New {
        /// Terminal columns.
        cols: u16,
        /// Terminal rows.
        rows: u16,
        /// Program path/name.
        program: String,
        /// Program arguments.
        args: Vec<String>,
    },
    /// Attach to a pane (bounded snapshot and optional follow).
    Attach {
        /// Pane identifier.
        pane: u32,
        /// Starting output offset.
        offset: u64,
        /// Maximum snapshot bytes.
        max: usize,
        /// Whether to stream subsequent output.
        follow: bool,
    },
    /// Send text input to a pane.
    Send {
        /// Pane identifier.
        pane: u32,
        /// Text payload (already newline-terminated unless raw).
        text: String,
    },
    /// Resize a pane.
    Resize {
        /// Pane identifier.
        pane: u32,
        /// New columns.
        cols: u16,
        /// New rows.
        rows: u16,
    },
    /// Close a pane.
    Close {
        /// Pane identifier.
        pane: u32,
    },
    /// Gracefully stop the daemon.
    Shutdown,
    /// Install shell integration scripts.
    InstallShell {
        /// Optional destination directory.
        dir: Option<PathBuf>,
    },
    /// Install terminfo sources/entries.
    InstallTerminfo {
        /// Optional destination directory.
        dir: Option<PathBuf>,
    },
    /// Print version and protocol information.
    Version,
    /// Print usage text.
    Help,
}

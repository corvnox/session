// SPDX-License-Identifier: GPL-3.0-or-later

//! Install reports for CLI output and tests.

use std::path::PathBuf;

/// Outcome of writing one install asset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Asset was written (created or replaced).
    Installed,
    /// Existing file already matched and was left untouched.
    Unchanged,
}

/// One file entry in an install report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileOutcome {
    /// File name inside the destination directory.
    pub name: String,
    /// Full destination path.
    pub path: PathBuf,
    /// Whether the file was written or already current.
    pub action: Action,
}

/// Summary of an install run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstallReport {
    /// Destination directory.
    pub directory: PathBuf,
    /// Written/unchanged files.
    pub files: Vec<FileOutcome>,
    /// Optional notes such as terminfo compilation status.
    pub notes: Vec<String>,
}

impl InstallReport {
    pub(crate) fn new(directory: PathBuf, files: Vec<FileOutcome>, notes: Vec<String>) -> Self {
        Self {
            directory,
            files,
            notes,
        }
    }

    /// Formats stable human-readable output lines for the CLI.
    #[must_use]
    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::with_capacity(self.files.len() + self.notes.len());
        for file in &self.files {
            let verb = match file.action {
                Action::Installed => "installed",
                Action::Unchanged => "unchanged",
            };
            lines.push(format!("{verb} {}", file.path.display()));
        }
        lines.extend(self.notes.iter().cloned());
        lines
    }
}

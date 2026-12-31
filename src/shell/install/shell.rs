// SPDX-License-Identifier: GPL-3.0-or-later

//! Shell integration asset installer.

use std::path::Path;

use super::super::assets::SHELL_SCRIPTS;
use super::super::error::ShellError;
use super::destination;
use super::file::{self, write_asset};
use super::report::InstallReport;

/// Installs embedded shell integration scripts into `dir` idempotently.
pub fn install_shell(dir: &Path) -> Result<InstallReport, ShellError> {
    destination::prepare_destination(dir)?;
    let mut files = Vec::with_capacity(SHELL_SCRIPTS.len());
    let mut total = 0_usize;
    for (name, content) in SHELL_SCRIPTS {
        total = total
            .checked_add(content.len())
            .ok_or_else(|| ShellError::Install("asset size overflow".into()))?;
        if total > file::MAX_TOTAL_BYTES {
            return Err(ShellError::Install("shell asset set exceeds limit".into()));
        }
        files.push(write_asset(dir, name, content)?);
    }
    Ok(InstallReport::new(dir.to_path_buf(), files, Vec::new()))
}

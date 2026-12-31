// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded idempotent asset file writer.

use std::path::Path;

use super::super::error::ShellError;
use super::report::{Action, FileOutcome};
use crate::persist::PersistError;
use crate::persist::secure;

pub(super) const MAX_ASSET_BYTES: usize = 512 * 1024;
pub(super) const MAX_TOTAL_BYTES: usize = 2 * 1024 * 1024;

pub(super) fn write_asset(
    dir: &Path,
    name: &str,
    content: &str,
) -> Result<FileOutcome, ShellError> {
    if content.len() > MAX_ASSET_BYTES {
        return Err(ShellError::Install("asset exceeds size limit".into()));
    }
    let path = dir.join(name);
    let action = match secure::read_bounded(&path, MAX_ASSET_BYTES) {
        Ok(existing) if existing == content.as_bytes() => Action::Unchanged,
        Ok(_) => {
            secure::write_atomic(&path, content.as_bytes(), 0o644)?;
            Action::Installed
        }
        Err(PersistError::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => {
            secure::write_atomic(&path, content.as_bytes(), 0o644)?;
            Action::Installed
        }
        Err(PersistError::TooLarge { .. }) => {
            return Err(ShellError::Install("existing asset exceeds limit".into()));
        }
        Err(PersistError::Io(error)) => return Err(ShellError::Io(error)),
        Err(PersistError::Corrupt(_)) | Err(PersistError::NoStateDir) => {
            return Err(ShellError::Install("existing asset unreadable".into()));
        }
    };
    Ok(FileOutcome {
        name: name.to_owned(),
        path,
        action,
    })
}

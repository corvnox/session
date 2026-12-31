// SPDX-License-Identifier: GPL-3.0-or-later

//! Child lifecycle queries for the stdio transport.

use corvnox_platform::{ExitInfo, PtyError};

use super::command::SshStdio;
use super::shared::{exit_from_status, lock};

pub(super) fn try_wait(transport: &mut SshStdio) -> Result<Option<ExitInfo>, PtyError> {
    let mut exit = lock(&transport.shared.exit);
    if let Some(info) = *exit {
        return Ok(Some(info));
    }
    let mut child = lock(&transport.shared.child);
    match child.try_wait() {
        Ok(Some(status)) => {
            let info = exit_from_status(&status);
            *exit = Some(info);
            Ok(Some(info))
        }
        Ok(None) => Ok(None),
        Err(error) => Err(PtyError::io("try_wait stdio transport", error)),
    }
}

pub(super) fn wait(transport: &mut SshStdio) -> Result<ExitInfo, PtyError> {
    let mut exit = lock(&transport.shared.exit);
    if let Some(info) = *exit {
        return Ok(info);
    }
    let mut child = lock(&transport.shared.child);
    let status = child
        .wait()
        .map_err(|error| PtyError::io("wait stdio transport", error))?;
    let info = exit_from_status(&status);
    *exit = Some(info);
    Ok(info)
}

pub(super) fn kill(transport: &mut SshStdio) -> Result<(), PtyError> {
    let mut child = lock(&transport.shared.child);
    child
        .kill()
        .map_err(|error| PtyError::io("kill stdio transport", error))
}

// SPDX-License-Identifier: GPL-3.0-or-later

//! `version` command output.

use std::io::Write;

use crate::cli::error::CliError;
use crate::ipc::PROTOCOL_VERSION;

pub(super) fn run(out: &mut dyn Write) -> Result<(), CliError> {
    writeln!(
        out,
        "corvnox-session {} protocol {}",
        env!("CARGO_PKG_VERSION"),
        PROTOCOL_VERSION
    )?;
    Ok(())
}

// SPDX-License-Identifier: GPL-3.0-or-later

//! OSC 133 prompt/command marks and OSC 9;4 progress reports.

use super::super::error::ShellError;

/// OSC 133 semantic prompt marker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PromptMark {
    /// Prompt start (`A`).
    PromptStart,
    /// Prompt end (`B`).
    PromptEnd,
    /// Command execution start (`C`).
    CommandStart,
    /// Command finished with exit status (`D;status`).
    CommandFinished(u8),
}

/// Encodes an OSC 133 marker with a validated status byte.
#[must_use]
pub fn osc133(mark: PromptMark) -> String {
    let payload = match mark {
        PromptMark::PromptStart => "A".to_owned(),
        PromptMark::PromptEnd => "B".to_owned(),
        PromptMark::CommandStart => "C".to_owned(),
        PromptMark::CommandFinished(status) => format!("D;{status}"),
    };
    format!("\u{1b}]133;{payload}\u{7}")
}

/// Validates `status` in `0..=255` and encodes an OSC 133 D marker.
pub fn osc133_finished(status: i32) -> Result<String, ShellError> {
    let status = u8::try_from(status).map_err(|_| ShellError::InvalidStatus)?;
    Ok(osc133(PromptMark::CommandFinished(status)))
}

/// Validates state/target and encodes OSC 9;4 progress.
pub fn osc94(state: u8, percent: u16) -> Result<String, ShellError> {
    if state > 3 || percent > 100 {
        return Err(ShellError::InvalidProgress);
    }
    Ok(format!("\u{1b}]9;4;{state};{percent}\u{7}"))
}

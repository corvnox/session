// SPDX-License-Identifier: GPL-3.0-or-later

//! Root parser for persisted session state.

use super::super::bounds::{MAX_RECORDS, MAX_STATE_BYTES, STATE_VERSION};
use super::super::model::PersistedSession;
use super::pane::parse_pane;
use crate::layout::{self, MAX_LAYOUT_BYTES};
use crate::percent::decode_token;
use crate::persist::error::PersistError;

pub(crate) fn parse_session(
    input: &str,
    max_bytes: usize,
) -> Result<PersistedSession, PersistError> {
    if input.len() > max_bytes.min(MAX_STATE_BYTES) {
        return Err(PersistError::TooLarge {
            limit: max_bytes.min(MAX_STATE_BYTES),
        });
    }
    let lines: Vec<&str> = input.lines().collect();
    if lines.len() > MAX_RECORDS + 4 {
        return Err(PersistError::TooLarge {
            limit: MAX_STATE_BYTES,
        });
    }
    if lines.first().copied() != Some(&format!("corvnox-session-state {STATE_VERSION}")) {
        return Err(PersistError::Corrupt("invalid state header".into()));
    }
    let layout_line = *lines
        .get(1)
        .ok_or_else(|| PersistError::Corrupt("missing layout line".into()))?;
    let layout_encoded = layout_line
        .strip_prefix("layout =")
        .ok_or_else(|| PersistError::Corrupt("invalid layout line".into()))?;
    let layout_text = decode_token(layout_encoded, MAX_LAYOUT_BYTES)
        .map_err(|_| PersistError::Corrupt("invalid layout encoding".into()))?;
    let layout = layout::deserialize(&layout_text, MAX_LAYOUT_BYTES)
        .map_err(|error| PersistError::Corrupt(error.to_string()))?;
    let panes_line = *lines
        .get(2)
        .ok_or_else(|| PersistError::Corrupt("missing panes line".into()))?;
    let count = panes_line
        .strip_prefix("panes ")
        .ok_or_else(|| PersistError::Corrupt("invalid panes line".into()))?
        .parse::<usize>()
        .map_err(|_| PersistError::Corrupt("invalid pane count".into()))?;
    if count > MAX_RECORDS || lines.len() != 3 + count {
        return Err(PersistError::Corrupt("pane count mismatch".into()));
    }
    let mut panes = Vec::with_capacity(count);
    for line in &lines[3..] {
        panes.push(parse_pane(line)?);
    }
    let session = PersistedSession {
        version: STATE_VERSION,
        layout,
        panes,
    };
    session.validate()?;
    Ok(session)
}

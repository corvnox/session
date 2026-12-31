// SPDX-License-Identifier: GPL-3.0-or-later

//! Deterministic serialization for persisted session state.

use super::bounds::{MAX_STATE_BYTES, STATE_VERSION};
use super::model::{PaneRecord, PersistedSession};
use crate::layout;
use crate::percent::encode_token;
use crate::persist::error::PersistError;

pub(crate) fn serialize_session(session: &PersistedSession) -> Result<String, PersistError> {
    session.validate()?;
    let layout_text = layout::serialize(&session.layout)
        .map_err(|error| PersistError::Corrupt(error.to_string()))?;
    let mut out = String::new();
    out.push_str(&format!("corvnox-session-state {}\n", STATE_VERSION));
    out.push_str(&format!(
        "layout ={}\n",
        encode_token(layout_text.as_bytes())
    ));
    out.push_str(&format!("panes {}\n", session.panes.len()));
    for pane in &session.panes {
        write_pane(pane, &mut out);
    }
    if out.len() > MAX_STATE_BYTES {
        return Err(PersistError::TooLarge {
            limit: MAX_STATE_BYTES,
        });
    }
    Ok(out)
}

fn write_pane(pane: &PaneRecord, out: &mut String) {
    out.push_str(&format!(
        "pane {} {} {} {} ={} {}",
        pane.id,
        pane.owner,
        pane.cols,
        pane.rows,
        encode_token(pane.program.as_bytes()),
        pane.args.len()
    ));
    for arg in &pane.args {
        out.push_str(&format!(" ={}", encode_token(arg.as_bytes())));
    }
    match &pane.cwd {
        Some(cwd) => out.push_str(&format!(" ={}\n", encode_token(cwd.as_bytes()))),
        None => out.push_str(" -\n"),
    }
}

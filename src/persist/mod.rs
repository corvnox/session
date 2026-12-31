// SPDX-License-Identifier: GPL-3.0-or-later

//! XDG state persistence for session layout and daemon state.

mod codec;
mod error;
mod paths;
pub(crate) mod secure;
mod state;

pub use codec::{MAX_ARGS, MAX_STATE_BYTES, PaneRecord, PersistedSession, STATE_VERSION};
pub use error::PersistError;
pub use paths::SessionPaths;
pub use state::load_state;

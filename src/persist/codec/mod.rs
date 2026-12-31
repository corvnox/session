// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded persisted session codec.

mod bounds;
mod model;
mod parse;
mod serialize;

pub use bounds::{MAX_ARGS, MAX_STATE_BYTES, STATE_VERSION};
pub use model::{PaneRecord, PersistedSession};
pub(crate) use parse::parse_session;
pub(crate) use serialize::serialize_session;

// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded session-state parser.

mod pane;
mod root;

pub(crate) use root::parse_session;

// SPDX-License-Identifier: GPL-3.0-or-later

//! Daemon session state: owned panes, layout and output buffers.

mod create;
mod io;
mod model;
mod persist;
mod pump;
mod spawn;

pub(crate) use model::SessionState;

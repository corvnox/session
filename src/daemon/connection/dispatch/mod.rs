// SPDX-License-Identifier: GPL-3.0-or-later

//! Request dispatch and response outcome types.

mod attach;
mod mutate;
mod outcome;
mod read;
mod root;
mod spawn;

pub(super) use outcome::Outcome;
pub(super) use root::dispatch;

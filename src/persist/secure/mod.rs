// SPDX-License-Identifier: GPL-3.0-or-later

//! Secure filesystem helpers: private directories, atomic writes and bounded reads.

mod bounded;
#[cfg(not(unix))]
mod portable;
#[cfg(unix)]
mod unix;

pub(crate) use bounded::read_bounded;
#[cfg(not(unix))]
pub(crate) use portable::{create_dir_private, write_atomic};
#[cfg(unix)]
pub(crate) use unix::{create_dir_private, write_atomic};

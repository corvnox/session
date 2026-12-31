// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded line parser for serialized layouts.

mod cursor;
mod node;
mod root;

pub use root::parse_layout;

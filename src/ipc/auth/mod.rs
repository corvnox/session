// SPDX-License-Identifier: GPL-3.0-or-later

//! Auth token store with `0600` persistence and capability ceilings.

mod random;
mod store;
mod token;

pub use super::access::ClientIdentity;
pub use token::{TokenRecord, TokenStore};

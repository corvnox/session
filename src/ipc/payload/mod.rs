// SPDX-License-Identifier: GPL-3.0-or-later

//! Operation-specific IPC payload codecs.

mod fields;
mod input;
mod list;
mod new;
mod output;
mod read;
mod resize;

pub use input::{decode_input, encode_input};
pub use list::{PaneInfo, decode_list, encode_list};
pub use new::{NewSpec, decode_new, encode_new};
pub use output::{OutputChunk, decode_output, encode_output};
pub use read::{AttachSpec, ReadSpec, decode_attach, decode_read, encode_attach, encode_read};
pub use resize::{decode_pane, decode_resize, encode_pane, encode_resize};

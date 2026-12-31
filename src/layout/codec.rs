// SPDX-License-Identifier: GPL-3.0-or-later

//! Layout codec facade with bounded deserialization and validated serialization.

use super::error::LayoutError;
use super::model::Layout;

/// Deserializes a layout, enforcing byte limits and structural validation.
pub fn deserialize(input: &str, max_bytes: usize) -> Result<Layout, LayoutError> {
    super::parse::parse_layout(input, max_bytes)
}

/// Serializes a layout after validating it against structural bounds.
pub fn serialize(layout: &Layout) -> Result<String, LayoutError> {
    layout.validate()?;
    Ok(super::serialize::serialize(layout))
}

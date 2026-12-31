// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded file reads with pre-allocation size checks.

use std::fs::File;
use std::io::Read;
use std::path::Path;

use super::super::error::PersistError;

/// Reads a file rejecting anything larger than `limit` bytes before allocation.
pub(crate) fn read_bounded(path: &Path, limit: usize) -> Result<Vec<u8>, PersistError> {
    let metadata = std::fs::metadata(path)?;
    if metadata.len() > limit as u64 {
        return Err(PersistError::TooLarge { limit });
    }
    let file = File::open(path)?;
    let mut bytes = Vec::with_capacity(usize::try_from(metadata.len()).unwrap_or(0));
    file.take(limit as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(PersistError::TooLarge { limit });
    }
    Ok(bytes)
}

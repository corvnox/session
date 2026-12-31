// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded per-pane output ring buffer with offset accounting.

use std::collections::VecDeque;

use crate::ipc::payload::OutputChunk;

/// Fixed-capacity byte buffer that drops oldest output and tracks offsets.
#[derive(Clone, Debug)]
pub struct OutputBuffer {
    bytes: VecDeque<u8>,
    base_offset: u64,
    end_offset: u64,
    limit: usize,
}

impl OutputBuffer {
    /// Creates an empty buffer bounded to `limit` bytes (minimum 1).
    #[must_use]
    pub fn new(limit: usize) -> Self {
        Self {
            bytes: VecDeque::new(),
            base_offset: 0,
            end_offset: 0,
            limit: limit.max(1),
        }
    }

    /// Appends output, evicting oldest bytes when over capacity.
    pub fn append(&mut self, chunk: &[u8]) {
        for &byte in chunk {
            if self.bytes.len() >= self.limit {
                self.bytes.pop_front();
                self.base_offset = self.base_offset.saturating_add(1);
            }
            self.bytes.push_back(byte);
            self.end_offset = self.end_offset.saturating_add(1);
        }
    }

    /// Returns the number of retained bytes.
    #[must_use]
    pub fn buffered_len(&self) -> usize {
        self.bytes.len()
    }

    /// Returns the oldest retained byte offset.
    #[must_use]
    pub fn base_offset(&self) -> u64 {
        self.base_offset
    }

    /// Returns the next byte offset.
    #[must_use]
    pub fn end_offset(&self) -> u64 {
        self.end_offset
    }

    /// Returns a bounded snapshot starting at or after `offset`.
    #[must_use]
    pub fn snapshot(&self, offset: u64, max: usize) -> OutputChunk {
        let start = offset.max(self.base_offset).min(self.end_offset);
        let dropped = start.saturating_sub(offset);
        let available = usize::try_from(self.end_offset.saturating_sub(start)).unwrap_or(0);
        let take = available.min(max);
        let skip = usize::try_from(start.saturating_sub(self.base_offset)).unwrap_or(0);
        let bytes = self.bytes.iter().skip(skip).take(take).copied().collect();
        OutputChunk {
            offset: start,
            next: start.saturating_add(take as u64),
            dropped,
            bytes,
        }
    }
}

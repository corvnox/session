// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded line cursor for layout parsing.

use super::super::error::LayoutError;

pub(super) const MAX_LINES: usize = 4096;

pub(super) struct Cursor<'a> {
    lines: Vec<&'a str>,
    index: usize,
}

impl<'a> Cursor<'a> {
    pub(super) fn new(input: &'a str) -> Result<Self, LayoutError> {
        let lines: Vec<&str> = input.lines().collect();
        if lines.len() > MAX_LINES {
            return Err(LayoutError::TooLarge);
        }
        Ok(Self { lines, index: 0 })
    }

    pub(super) fn is_done(&self) -> bool {
        self.index >= self.lines.len()
    }

    pub(super) fn next_line(&mut self) -> Result<&'a str, LayoutError> {
        let line = self
            .lines
            .get(self.index)
            .copied()
            .ok_or_else(|| LayoutError::malformed("unexpected end of layout"))?;
        self.index += 1;
        Ok(line)
    }

    pub(super) fn parse_u32(token: &str) -> Result<u32, LayoutError> {
        token
            .parse::<u32>()
            .map_err(|_| LayoutError::malformed("expected unsigned integer"))
    }

    pub(super) fn parse_u16(token: &str) -> Result<u16, LayoutError> {
        token
            .parse::<u16>()
            .map_err(|_| LayoutError::malformed("expected 16-bit integer"))
    }
}

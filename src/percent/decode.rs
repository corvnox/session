// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded percent-decoding.

use super::error::DecodeError;

/// Decodes a percent-encoded UTF-8 token, rejecting malformed or oversized input.
pub fn decode_token(input: &str, max_bytes: usize) -> Result<String, DecodeError> {
    let mut out = Vec::with_capacity(input.len().min(max_bytes));
    let bytes = input.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        let value = if byte == b'%' {
            let high = hex(*bytes.get(index + 1).ok_or(DecodeError::InvalidEscape)?)?;
            let low = hex(*bytes.get(index + 2).ok_or(DecodeError::InvalidEscape)?)?;
            index += 3;
            (high << 4) | low
        } else {
            index += 1;
            byte
        };
        if out.len() >= max_bytes {
            return Err(DecodeError::TooLarge);
        }
        out.push(value);
    }
    String::from_utf8(out).map_err(|_| DecodeError::InvalidUtf8)
}

fn hex(byte: u8) -> Result<u8, DecodeError> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        _ => Err(DecodeError::InvalidEscape),
    }
}

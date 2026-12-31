// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded line-and-payload framing over any `Read + Write` stream.

use std::io::{BufRead, BufReader, Read, Write};

use super::bounds::MAX_LINE_BYTES;
use super::error::IpcError;

/// Protocol stream wrapping a buffered reader and bounded frame writer.
pub struct ProtocolStream<S> {
    reader: BufReader<S>,
}

impl<S: Read + Write> ProtocolStream<S> {
    /// Wraps a connected stream.
    pub fn new(stream: S) -> Self {
        Self {
            reader: BufReader::new(stream),
        }
    }

    /// Returns a shared reference to the underlying stream.
    pub fn get_ref(&self) -> &S {
        self.reader.get_ref()
    }

    /// Writes a line header followed by its payload, enforcing `max_payload`.
    pub fn write_frame(
        &mut self,
        header: &str,
        payload: &[u8],
        max_payload: usize,
    ) -> Result<(), IpcError> {
        if header.len() + 1 > MAX_LINE_BYTES || !header.is_ascii() {
            return Err(IpcError::Protocol("header too large or non-ASCII".into()));
        }
        if payload.len() > max_payload {
            return Err(IpcError::TooLarge { limit: max_payload });
        }
        let mut frame = Vec::with_capacity(header.len() + 1 + payload.len());
        frame.extend_from_slice(header.as_bytes());
        frame.push(b'\n');
        frame.extend_from_slice(payload);
        let stream = self.reader.get_mut();
        stream.write_all(&frame)?;
        stream.flush()?;
        Ok(())
    }

    /// Reads one bounded ASCII line (without trailing CR/LF).
    pub fn read_line(&mut self) -> Result<String, IpcError> {
        let mut out = Vec::new();
        loop {
            let available = self.reader.fill_buf()?;
            if available.is_empty() {
                return Err(IpcError::Protocol("unexpected end of stream".into()));
            }
            let newline = available.iter().position(|&byte| byte == b'\n');
            let take = newline.map_or(available.len(), |index| index + 1);
            if out.len() + take > MAX_LINE_BYTES {
                return Err(IpcError::TooLarge {
                    limit: MAX_LINE_BYTES,
                });
            }
            out.extend_from_slice(&available[..take]);
            self.reader.consume(take);
            if newline.is_some() {
                break;
            }
        }
        while matches!(out.last(), Some(b'\n' | b'\r')) {
            out.pop();
        }
        if !out.is_ascii() || out.contains(&0) {
            return Err(IpcError::Protocol("line is not ASCII".into()));
        }
        String::from_utf8(out).map_err(|_| IpcError::Protocol("invalid line encoding".into()))
    }

    /// Reads an exact payload after bounds checking `len <= max`.
    pub fn read_payload(&mut self, len: usize, max: usize) -> Result<Vec<u8>, IpcError> {
        if len > max {
            return Err(IpcError::TooLarge { limit: max });
        }
        let mut payload = vec![0_u8; len];
        self.reader.read_exact(&mut payload)?;
        Ok(payload)
    }
}

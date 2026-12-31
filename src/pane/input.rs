// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{KeyEvent, MouseEvent};

use super::state::{MAX_PENDING_INPUT_BYTES, Pane};
use crate::error::SessionError;

impl Pane {
    /// Encodes and queues a key event, flushing immediately when possible.
    pub fn send_key(&mut self, event: &KeyEvent) -> Result<(), SessionError> {
        let mut bytes = Vec::new();
        self.encoder.encode_key(event, &mut bytes);
        self.queue_user_input(&bytes)
    }

    /// Encodes and queues a mouse event; returns `false` when unreported.
    pub fn send_mouse(&mut self, event: &MouseEvent) -> Result<bool, SessionError> {
        let mut bytes = Vec::new();
        if !self.encoder.encode_mouse(event, &mut bytes) {
            return Ok(false);
        }
        self.queue_user_input(&bytes)?;
        Ok(true)
    }

    /// Encodes and queues focus in/out; returns `false` when unreported.
    pub fn send_focus(&mut self, focused: bool) -> Result<bool, SessionError> {
        let mut bytes = Vec::new();
        if !self.encoder.encode_focus(focused, &mut bytes) {
            return Ok(false);
        }
        self.queue_user_input(&bytes)?;
        Ok(true)
    }

    /// Encodes and queues a bounded UTF-8 paste.
    pub fn send_paste(&mut self, text: &str) -> Result<(), SessionError> {
        let mut bytes = Vec::new();
        self.encoder.encode_paste(text, &mut bytes)?;
        self.queue_user_input(&bytes)
    }

    /// Encodes and queues committed IME text as UTF-8.
    pub fn send_ime_commit(&mut self, text: &str) -> Result<(), SessionError> {
        let mut bytes = Vec::new();
        self.encoder.encode_ime_commit(text, &mut bytes);
        self.queue_user_input(&bytes)
    }

    /// Queues raw protocol reply bytes (such as graphics query responses) for
    /// the PTY, respecting the same bounded pending-input budget as input.
    pub fn send_protocol_reply(&mut self, bytes: &[u8]) -> Result<(), SessionError> {
        self.queue_user_input(bytes)
    }

    /// Checks the bounded pending-input budget before appending bytes.
    pub(crate) fn ensure_pending_capacity(&self, additional: usize) -> Result<(), SessionError> {
        let limit = MAX_PENDING_INPUT_BYTES;
        match self.pending_input.len().checked_add(additional) {
            Some(total) if total <= limit => Ok(()),
            _ => Err(SessionError::InputBackpressure { limit }),
        }
    }

    fn queue_user_input(&mut self, bytes: &[u8]) -> Result<(), SessionError> {
        if bytes.is_empty() {
            return Ok(());
        }
        self.ensure_pending_capacity(bytes.len())?;
        self.pending_input.extend(bytes);
        self.flush_input()?;
        Ok(())
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later

//! Single PTY-backed pane wiring kernel screen, input encoder and PTY handle.

use std::collections::VecDeque;

use corvnox_input::{InputEncoder, InputModes, KeyEvent, MouseEvent};
use corvnox_kernel::{CoreEvent, Screen, Terminal, TerminalColors, TerminalConfig};
use corvnox_platform::{ExitInfo, PtyHandle, PtySize};

use crate::error::SessionError;

/// Maximum bytes waiting for the PTY master before input is refused.
pub const MAX_PENDING_INPUT_BYTES: usize = 4 * 1024 * 1024;

/// Summary of one bounded direct-mode pump.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PumpReport {
    /// Output bytes parsed by the kernel.
    pub output_bytes: usize,
    /// Protocol replies queued as PTY input.
    pub replies_queued: usize,
    /// Pending input bytes written to the PTY.
    pub input_bytes_written: usize,
    /// Whether the PTY reached EOF.
    pub eof: bool,
    /// Whether more output may be waiting beyond the per-pump budget.
    pub output_budget_exhausted: bool,
    /// Child exit information once it has been reaped.
    pub exit: Option<ExitInfo>,
}

/// One PTY child with its terminal screen and deterministic input encoder.
pub struct Pane {
    pub(crate) handle: Box<dyn PtyHandle>,
    pub(crate) terminal: Terminal,
    pub(crate) encoder: InputEncoder,
    pub(crate) pending_input: VecDeque<u8>,
    pub(crate) size: PtySize,
    pub(crate) eof: bool,
    pub(crate) exit: Option<ExitInfo>,
}

impl Pane {
    /// Creates a pane around an already spawned PTY handle with the default
    /// terminal configuration for `size`.
    #[must_use]
    pub fn new(handle: Box<dyn PtyHandle>, size: PtySize) -> Self {
        let cols = usize::from(size.cols.max(1));
        let rows = usize::from(size.rows.max(1));
        Self::new_with_config(handle, size, TerminalConfig::new(cols, rows))
    }

    /// Creates a pane with personalised terminal colours.
    #[must_use]
    pub fn new_with_colors(
        handle: Box<dyn PtyHandle>,
        size: PtySize,
        colors: TerminalColors,
    ) -> Self {
        let cols = usize::from(size.cols.max(1));
        let rows = usize::from(size.rows.max(1));
        Self::new_with_config_and_colors(handle, size, TerminalConfig::new(cols, rows), colors)
    }

    /// Creates a pane around an already spawned PTY handle with an explicit
    /// kernel configuration.
    ///
    /// Dimensions come from `size`, not from `config`: `config.cols` and
    /// `config.rows` are overridden with `size.cols` and `size.rows` (each
    /// clamped to at least 1) so the PTY grid and kernel screen always agree.
    /// All other fields (`scrollback_lines`, `parser_limits`, `policy`) are
    /// preserved as supplied.
    #[must_use]
    pub fn new_with_config(
        handle: Box<dyn PtyHandle>,
        size: PtySize,
        config: TerminalConfig,
    ) -> Self {
        Self::new_with_config_and_colors(handle, size, config, TerminalColors::default())
    }

    /// Creates a pane with an explicit kernel configuration and initial
    /// personalisable terminal colours.
    #[must_use]
    pub fn new_with_config_and_colors(
        handle: Box<dyn PtyHandle>,
        size: PtySize,
        config: TerminalConfig,
        colors: TerminalColors,
    ) -> Self {
        let cols = usize::from(size.cols.max(1));
        let rows = usize::from(size.rows.max(1));
        let terminal = Terminal::with_colors(
            TerminalConfig {
                cols,
                rows,
                ..config
            },
            colors,
        );
        let encoder = InputEncoder::new(InputModes::new());
        let mut pane = Self {
            handle,
            terminal,
            encoder,
            pending_input: VecDeque::new(),
            size,
            eof: false,
            exit: None,
        };
        pane.sync_modes();
        pane
    }

    /// Returns the current kernel screen.
    #[must_use]
    pub fn screen(&self) -> &Screen {
        self.terminal.screen()
    }

    /// Returns the underlying terminal kernel.
    #[must_use]
    pub fn terminal(&self) -> &Terminal {
        &self.terminal
    }

    /// Drains queued kernel events.
    pub fn take_events(&mut self) -> Vec<CoreEvent> {
        self.terminal.take_events()
    }

    /// Returns the current pane size.
    #[must_use]
    pub fn size(&self) -> PtySize {
        self.size
    }

    /// Returns whether the PTY reached EOF.
    #[must_use]
    pub fn is_eof(&self) -> bool {
        self.eof
    }

    /// Returns child exit information once observed.
    #[must_use]
    pub fn exit_info(&self) -> Option<ExitInfo> {
        self.exit
    }

    /// Returns the number of input bytes waiting for the PTY.
    #[must_use]
    pub fn pending_input_len(&self) -> usize {
        self.pending_input.len()
    }

    /// Synchronizes the input encoder's public modes from the kernel.
    pub(crate) fn sync_modes(&mut self) {
        let modes = self.terminal.modes();
        let target = self.encoder.modes_mut();
        target.application_cursor_keys = modes.application_cursor_keys();
        target.application_keypad = modes.application_keypad();
        target.bracketed_paste = modes.bracketed_paste();
        target.focus_events = modes.focus_events();
        target.mouse_sgr = modes.mouse_sgr();
        target.mouse_urxvt = modes.mouse_urxvt();
        target.mouse_utf8 = modes.mouse_utf8();
        target.mouse_pixel = modes.mouse_pixel();
        target.mouse_mode = match modes.mouse_mode() {
            corvnox_kernel::MouseMode::Off => corvnox_input::MouseMode::Off,
            corvnox_kernel::MouseMode::X10 => corvnox_input::MouseMode::X10,
            corvnox_kernel::MouseMode::Normal => corvnox_input::MouseMode::Normal,
            corvnox_kernel::MouseMode::ButtonEvent => corvnox_input::MouseMode::ButtonEvent,
            corvnox_kernel::MouseMode::AnyEvent => corvnox_input::MouseMode::AnyEvent,
        };
    }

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

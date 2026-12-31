// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::VecDeque;

use corvnox_input::{InputEncoder, InputModes};
use corvnox_kernel::{Terminal, TerminalColors, TerminalConfig};
use corvnox_platform::{PtyHandle, PtySize};

use super::state::Pane;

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
}

// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::VecDeque;

use corvnox_input::InputEncoder;
use corvnox_kernel::Terminal;
use corvnox_platform::{ExitInfo, PtyHandle, PtySize};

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

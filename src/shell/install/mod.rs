// SPDX-License-Identifier: GPL-3.0-or-later

//! Shell and terminfo asset installation helpers.

mod destination;
mod file;
mod report;
mod shell;
mod terminfo;

pub use destination::{default_shell_dir, default_terminfo_dir};
pub use report::{Action, FileOutcome, InstallReport};
pub use shell::install_shell;
pub use terminfo::install_terminfo;

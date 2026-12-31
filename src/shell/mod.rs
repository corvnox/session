// SPDX-License-Identifier: GPL-3.0-or-later

//! Shell integration helpers: OSC encoders, asset installers and SSH bootstrap.

mod assets;
mod error;
pub mod install;
mod osc;
mod remote;

pub use error::ShellError;
pub use install::{
    Action, FileOutcome, InstallReport, default_shell_dir, default_terminfo_dir, install_shell,
    install_terminfo,
};
pub use osc::{
    PromptMark, osc_title, osc7, osc94, osc133, osc133_finished, percent_path, sanitize_host,
    sanitize_title,
};
pub use remote::{
    remote_attach_argv, remote_bootstrap_script, ssh_helper_source, validate_ssh_host,
};

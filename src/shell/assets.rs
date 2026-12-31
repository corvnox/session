// SPDX-License-Identifier: GPL-3.0-or-later

//! Embedded copies of the repository shell and terminfo release assets.

pub(crate) const SHELL_SCRIPTS: &[(&str, &str)] = &[
    ("bash.sh", include_str!("../../shell/bash.sh")),
    ("zsh.zsh", include_str!("../../shell/zsh.zsh")),
    ("fish.fish", include_str!("../../shell/fish.fish")),
    ("nushell.nu", include_str!("../../shell/nushell.nu")),
    ("pwsh.ps1", include_str!("../../shell/pwsh.ps1")),
    ("ssh-helper.sh", include_str!("../../shell/ssh-helper.sh")),
];

pub(crate) const TERMINFO_SOURCES: &[(&str, &str)] = &[
    ("corvnox.ti", include_str!("../../terminfo/corvnox.ti")),
    (
        "xterm-corvnox.ti",
        include_str!("../../terminfo/xterm-corvnox.ti"),
    ),
];

pub const SSH_HELPER_SOURCE: &str = include_str!("../../shell/ssh-helper.sh");

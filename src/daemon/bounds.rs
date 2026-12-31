// SPDX-License-Identifier: GPL-3.0-or-later

//! Daemon bounds, defaults and systemd user unit template.

use std::time::Duration;

/// Default per-pane bounded output buffer (256 KiB).
pub const DEFAULT_OUTPUT_LIMIT: usize = 256 * 1024;
/// Default pump/poll interval.
pub const DEFAULT_POLL_INTERVAL: Duration = Duration::from_millis(5);
/// Maximum concurrent client connections.
pub const MAX_CLIENTS: usize = 64;

/// Systemd user service template for the session daemon.
pub const SYSTEMD_UNIT_TEMPLATE: &str = "[Unit]\n\
Description=Corvnox Terminal session daemon\n\
Documentation=man:corvnox-session(1)\n\
\n\
[Service]\n\
Type=simple\n\
ExecStart=%h/.cargo/bin/corvnox-session daemon\n\
Restart=on-failure\n\
RestartSec=1\n\
\n\
[Install]\n\
WantedBy=default.target\n";

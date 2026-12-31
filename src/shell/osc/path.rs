// SPDX-License-Identifier: GPL-3.0-or-later

//! OSC 7 host sanitization and percent-encoded working-directory URLs.

use crate::percent::encode_path;

/// Restricts host to `[A-Za-z0-9.-]`, falling back to `localhost`.
#[must_use]
pub fn sanitize_host(host: &str) -> String {
    let filtered: String = host
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-'))
        .collect();
    if filtered.is_empty() {
        "localhost".to_owned()
    } else {
        filtered
    }
}

/// Percent-encodes a path byte-wise, keeping `/` and forcing a leading slash.
#[must_use]
pub fn percent_path(path: &str) -> String {
    let normalized = if path.is_empty() {
        "/".to_owned()
    } else if path.starts_with('/') {
        path.to_owned()
    } else {
        format!("/{path}")
    };
    encode_path(&normalized)
}

/// Builds a sanitized OSC 7 cwd report (`ESC ] 7 ; file://host/path BEL`).
#[must_use]
pub fn osc7(host: &str, cwd: &str) -> String {
    format!(
        "\u{1b}]7;file://{}{}\u{7}",
        sanitize_host(host),
        percent_path(cwd)
    )
}

// SPDX-License-Identifier: GPL-3.0-or-later

//! Sanitized OSC 2 title stripping controls and bidi overrides.

const MAX_TITLE_CHARS: usize = 256;

/// Removes C0/DEL controls and bidi override/isolate controls, truncated to 256 chars.
#[must_use]
pub fn sanitize_title(title: &str) -> String {
    title
        .chars()
        .filter(|&ch| !ch.is_control() && !is_bidi_control(ch))
        .take(MAX_TITLE_CHARS)
        .collect()
}

/// Builds a sanitized OSC 2 title report.
#[must_use]
pub fn osc_title(title: &str) -> String {
    format!("\u{1b}]2;{}\u{7}", sanitize_title(title))
}

fn is_bidi_control(ch: char) -> bool {
    matches!(
        ch as u32,
        0x202A..=0x202E | 0x2066..=0x2069
    )
}

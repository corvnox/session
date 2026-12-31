// SPDX-License-Identifier: GPL-3.0-or-later

//! Safe SSH host validation and remote attach bootstrap generation.

use super::assets::SSH_HELPER_SOURCE;
use super::error::ShellError;

/// Validates a `USER@HOST` style destination against option injection.
pub fn validate_ssh_host(host: &str) -> Result<(), ShellError> {
    if host.is_empty()
        || host.starts_with('-')
        || host.len() > 255
        || !host.chars().all(|ch| {
            ch.is_ascii_alphanumeric() || matches!(ch, '@' | '.' | '_' | '-' | ':' | '[' | ']')
        })
    {
        return Err(ShellError::InvalidHost);
    }
    Ok(())
}

/// Validates a supported terminfo name.
fn validate_term(term: &str) -> Result<(), ShellError> {
    match term {
        "corvnox" | "xterm-corvnox" => Ok(()),
        _ => Err(ShellError::InvalidHost),
    }
}

/// Builds ssh argv for attaching a stdio transport to `host`.
pub fn remote_attach_argv(
    host: &str,
    term: &str,
    remote_command: Option<&str>,
) -> Result<Vec<String>, ShellError> {
    validate_ssh_host(host)?;
    validate_term(term)?;
    let mut argv = vec![
        "-T".to_owned(),
        "-o".to_owned(),
        format!("SetEnv=TERM={term}"),
        host.to_owned(),
    ];
    if let Some(command) = remote_command {
        argv.push(command.to_owned());
    }
    Ok(argv)
}

/// Generates a self-contained shell bootstrap script for SSH attach.
pub fn remote_bootstrap_script(host: &str, term: &str) -> Result<String, ShellError> {
    validate_ssh_host(host)?;
    validate_term(term)?;
    Ok(format!(
        "#!/bin/sh\n# Generated Corvnox remote attach bootstrap\nset -eu\nexec env TERM='{term}' ssh -t -- '{host}'\n"
    ))
}

/// Returns the embedded `ssh-helper.sh` release asset source.
#[must_use]
pub fn ssh_helper_source() -> &'static str {
    SSH_HELPER_SOURCE
}

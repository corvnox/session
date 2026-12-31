// SPDX-License-Identifier: GPL-3.0-or-later

pub(super) fn parse(args: &[&str]) -> Result<corvnox_session::cli::Cli, String> {
    corvnox_session::cli::parse_args(args.iter().map(|arg| (*arg).to_owned()).collect())
        .map_err(|error| error.to_string())
}

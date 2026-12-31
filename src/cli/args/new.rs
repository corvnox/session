// SPDX-License-Identifier: GPL-3.0-or-later

//! `new` command argument parsing.

use super::command::Command;
use super::globals::parse_u16;
use crate::cli::error::CliError;

const MAX_ARGS: usize = 32;
const MAX_FIELD_BYTES: usize = 4096;
const MAX_PROGRAM_BYTES: usize = 1024;

pub(super) fn parse(args: &[String]) -> Result<Command, CliError> {
    let mut cols = 80_u16;
    let mut rows = 24_u16;
    let mut program = "/bin/sh".to_owned();
    let mut arguments = Vec::new();
    let mut index = 0;
    while index < args.len() {
        let arg = &args[index];
        match arg.as_str() {
            "--cols" => {
                index += 1;
                cols = parse_u16(expect(args, index, "--cols")?, "cols")?;
            }
            "--rows" => {
                index += 1;
                rows = parse_u16(expect(args, index, "--rows")?, "rows")?;
            }
            "--program" => {
                index += 1;
                let value = expect(args, index, "--program")?;
                if value.is_empty() || value.len() > MAX_PROGRAM_BYTES {
                    return Err(CliError::Usage("invalid program".into()));
                }
                program = value.to_owned();
            }
            "--arg" => {
                index += 1;
                push_arg(&mut arguments, expect(args, index, "--arg")?)?;
            }
            "--" => {
                for extra in &args[index + 1..] {
                    push_arg(&mut arguments, extra)?;
                }
                break;
            }
            other => return Err(CliError::Usage(format!("unknown new option: {other}"))),
        }
        index += 1;
    }
    Ok(Command::New {
        cols,
        rows,
        program,
        args: arguments,
    })
}

fn expect<'a>(args: &'a [String], index: usize, flag: &str) -> Result<&'a str, CliError> {
    args.get(index)
        .map(String::as_str)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| CliError::Usage(format!("{flag} requires a value")))
}

fn push_arg(arguments: &mut Vec<String>, value: &str) -> Result<(), CliError> {
    if arguments.len() >= MAX_ARGS || value.len() > MAX_FIELD_BYTES {
        return Err(CliError::Usage("too many or oversized args".into()));
    }
    arguments.push(value.to_owned());
    Ok(())
}

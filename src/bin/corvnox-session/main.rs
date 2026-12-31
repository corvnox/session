// SPDX-License-Identifier: GPL-3.0-or-later

//! Binary entry point for `corvnox-session`.

#[cfg(unix)]
fn main() {
    use corvnox_session::cli::{parse_args, run};
    use std::io::{self, Write};
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cli = match parse_args(args) {
        Ok(cli) => cli,
        Err(error) => {
            let _ = writeln!(io::stderr(), "corvnox-session: {error}");
            std::process::exit(2);
        }
    };
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    if let Err(error) = run(cli, &mut out) {
        let _ = out.flush();
        let _ = writeln!(io::stderr(), "corvnox-session: {error}");
        std::process::exit(1);
    }
    let _ = out.flush();
}

#[cfg(not(unix))]
fn main() {
    eprintln!("corvnox-session daemon and IPC require Unix");
    std::process::exit(1);
}
